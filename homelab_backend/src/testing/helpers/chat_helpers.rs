use axum::http::StatusCode;
use futures::{SinkExt, StreamExt};
use serde_json::json;
use std::time::Duration;
use tokio::{net::TcpStream, time::timeout};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite};

use crate::{
    models::chat::{
        chat_channel::ReturnChannel,
        message::ChatMessage,
        packet::{WebSocketError, WebSocketRequest, WebSocketResponse},
        validation::CreateChannelSchema,
    },
    testing::TestHelper,
};

impl TestHelper {
    pub async fn create_chat_channel(&self, token: &str, chat_channel: &CreateChannelSchema) -> Result<ReturnChannel, (StatusCode, String)> {
        let data = json!(chat_channel);
        self.post_request("/chat/channels", data, Some(token)).await
    }

    pub async fn subscribe_to_channel(&self, token: &str, channel_id: &str) -> Result<ReturnChannel, (StatusCode, String)> {
        let data = json!({"channel_id": channel_id});
        self.put_request("/chat/channels/subscribe", data, token).await
    }

    pub async fn unsubscribe_from_channel(&self, token: &str, channel_id: &str) -> Result<ReturnChannel, (StatusCode, String)> {
        let data = json!({"channel_id": channel_id});
        self.put_request("/chat/channels/unsubscribe", data, token).await
    }

    pub async fn list_channels(&self, token: &str, query_params: &str) -> Result<Vec<ReturnChannel>, (StatusCode, String)> {
        let path = format!("/chat/channels{query_params}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn get_channel_by_id(&self, token: &str, channel_id: &str) -> Result<ReturnChannel, (StatusCode, String)> {
        let path = format!("/chat/channels/{channel_id}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn receive_chat_message(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> Result<ChatMessage, WebSocketError> {
        match self.guarded_receive_data_from_socket(socket).await {
            WebSocketResponse::SendChatMessage(chat_message) => Ok(chat_message),
            WebSocketResponse::SendError(ws_err) => Err(ws_err),
            WebSocketResponse::MessageCreated(_message_created) => {
                // When a user creates a message they are sent a MessageCreated, but it is not guaranteed which order
                // the two responses will come in. Try to poll again
                match self.guarded_receive_data_from_socket(socket).await {
                    WebSocketResponse::SendChatMessage(chat_message) => Ok(chat_message),
                    WebSocketResponse::SendError(ws_err) => Err(ws_err),
                    _ => panic!("Should only SendChatMessage or SendError when getting a chat message"),
                }
            }
            WebSocketResponse::SendUpdatedChatMessage(updated_message) => Ok(updated_message),
            _ => panic!("Should only receive SendChatMessage or SendError when getting a chat message"),
        }
    }

    pub async fn receive_chat_state(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> Result<Vec<ChatMessage>, WebSocketError> {
        match self.guarded_receive_data_from_socket(socket).await {
            WebSocketResponse::SendChatState(chat_messages) => Ok(chat_messages),
            WebSocketResponse::SendError(ws_err) => Err(ws_err),
            _ => panic!("Should only receive SendChatState or SendError when getting chat state"),
        }
    }

    // Wrap the function which actually gets the message in a timeout so we panic if there is no data
    // in the socket, rather than hang endlessly
    async fn guarded_receive_data_from_socket(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> WebSocketResponse {
        match timeout(Duration::from_secs(10), self.receive_data_from_socket(socket)).await {
            Ok(ws_response_data) => ws_response_data,
            Err(_) => panic!("Failed to receive a chat message on a websocket client"),
        }
    }

    async fn receive_data_from_socket(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>) -> WebSocketResponse {
        match socket.next().await {
            Some(server_res) => match server_res {
                Ok(server_message) => match server_message {
                    tungstenite::Message::Text(msg) => serde_json::from_str::<WebSocketResponse>(msg.as_str())
                        .expect("Failed to deserialize chat creation response into a WebSocketResponse"),
                    _ => panic!("Server should respond with a Message::Text variant when receiving data"),
                },
                Err(e) => panic!("Server responded with error: {e}"),
            },
            None => panic!("Failed to get a response from the server when one was expected"),
        }
    }

    // Wrap the function which actually sends the message in a timeout so we panic if the async
    // operation fails
    pub async fn send_websocket_request(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>, data: &WebSocketRequest) {
        match timeout(Duration::from_secs(10), self.send_data_over_socket(socket, data)).await {
            Ok(()) => (),
            Err(_) => panic!("Failed to send data on a websocket client"),
        }
    }

    async fn send_data_over_socket(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>, data: &WebSocketRequest) {
        let serialized = serde_json::to_string(data).expect("Failed to serialize WebSocketRequest");
        socket
            .send(tungstenite::Message::Text(serialized.into()))
            .await
            .expect("Failed to send data over a websocket");
    }

    pub async fn send_arbitrary_data(&self, socket: &mut WebSocketStream<MaybeTlsStream<TcpStream>>, data: String) {
        match timeout(Duration::from_secs(10), socket.send(tungstenite::Message::Text(data.into()))).await {
            Ok(_) => (),
            Err(_) => panic!("Failed to send arbitrary data over the websocket"),
        }
    }
}
