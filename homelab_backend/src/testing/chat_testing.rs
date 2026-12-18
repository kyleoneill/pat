#[cfg(test)]
mod chat_testing {
    use crate::{
        models::chat::{
            chat_channel::{ChannelType, ReturnChannel},
            packet::{RequestMessagesSchema, WebSocketRequest},
            validation::{CreateChannelSchema, CreateMessageSchema, EditMessageSchema},
        },
        testing::{FAKE_MONGO_ID, TestHelper, TestUser},
    };

    use hyper::StatusCode;

    struct ChatHelper {
        users: Vec<TestUser>,
        channels: Vec<ReturnChannel>,
    }

    impl ChatHelper {
        pub async fn setup_chat(test_helper: &TestHelper, user_and_channel_count: usize) -> Self {
            let mut users: Vec<TestUser> = Vec::new();
            let mut channels: Vec<ReturnChannel> = Vec::new();
            for n in 0..user_and_channel_count {
                let username = format!("user-{}", n);
                let password = format!("user-{}", n);

                let test_user = TestUser::new(test_helper, Some(username.as_str()), Some(password.as_str())).await;

                // Create a channel for the user
                let data = CreateChannelSchema {
                    name: Some(format!("channel-{}", n)),
                    channel_type: 0,
                    slug: format!("channel-{}", n),
                };
                let channel = test_helper
                    .create_chat_channel(test_user.get_token(), &data)
                    .await
                    .expect("Failed to create a chat channel");

                users.push(test_user);
                channels.push(channel);
            }
            Self { users, channels }
        }
    }

    #[tokio::test]
    async fn chat_channels_crud() {
        let helper = TestHelper::init().await;

        // Get our user so we have their id
        let user = TestUser::new(&helper, Some("foo"), Some("foo")).await;
        let user_two = TestUser::new(&helper, Some("second"), Some("second")).await;

        // Create a channel without a name
        let data = CreateChannelSchema {
            name: None,
            channel_type: 0,
            slug: "test_channel".to_string(),
        };
        let first_channel = helper
            .create_chat_channel(user.get_token(), &data)
            .await
            .expect("Failed to create a chat channel");
        assert_eq!(first_channel.name, None);
        assert_eq!(first_channel.slug.as_str(), "test_channel");
        assert_eq!(first_channel.channel_type, ChannelType::DirectMessage);
        assert_eq!(first_channel.pinned_messages.len(), 0);
        assert_eq!(first_channel.subscribers, vec![user.clone().into()]);
        assert_eq!(first_channel.owner_id, user.user_id.as_str());
        assert_eq!(first_channel.most_recent_message_id, 0);

        // Create a named group-chat channel
        let data_two = CreateChannelSchema {
            name: Some("My Channel".to_string()),
            channel_type: 1,
            slug: "second_channel".to_string(),
        };
        let second_channel = helper
            .create_chat_channel(user.get_token(), &data_two)
            .await
            .expect("Failed to create a chat channel with a name");
        assert_eq!(second_channel.name, Some("My Channel".to_string()));
        assert_eq!(second_channel.channel_type, ChannelType::Group);

        // Try to create a channel with a duplicate slug for a user, which should fail
        match helper.create_chat_channel(user.get_token(), &data).await {
            Ok(_) => panic!("Creating a chat channel with a duplicate slug for a user should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::BAD_REQUEST,
                "Creating a chat channel with a duplicate slug for a user should 400"
            ),
        };

        // Create a channel with a duplicate slug, but for a new user which should be fine
        let third_channel = helper
            .create_chat_channel(user_two.get_token(), &data)
            .await
            .expect("Failed to create a chat channel");
        assert_eq!(third_channel.slug.as_str(), "test_channel");
        assert_eq!(third_channel.subscribers, vec![user_two.clone().into()]);
        assert_eq!(third_channel.owner_id, user_two.user_id.as_str());

        // Try to subscribe to a channel that doesn't exist
        match helper.subscribe_to_channel(user.get_token(), FAKE_MONGO_ID).await {
            Ok(_) => panic!("Subscribing to a non-existent channel should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Subscribing to a chat channel that doesn't exist should 404"
            ),
        };

        // Try to get a channel that does not exist
        match helper.get_channel_by_id(user.get_token(), FAKE_MONGO_ID).await {
            Ok(_) => panic!("Getting a channel by a non-existent ID should fail"),
            Err((status_code, _msg)) => assert_eq!(status_code, StatusCode::NOT_FOUND, "Getting a channel by a non-existent ID should 404"),
        };

        // Subscribe to a channel
        let subscribed_channel = helper
            .subscribe_to_channel(user.get_token(), third_channel._id.as_str())
            .await
            .expect("Failed to subscribe to another users chat channel");
        assert!(subscribed_channel.subscribers.contains(&user.clone().into()));

        // Get a chat channel, verify that the subscriber list looks correct
        let get_channel = helper
            .get_channel_by_id(user.get_token(), first_channel._id.as_str())
            .await
            .expect("Failed to get a chat channel by ID");
        assert_eq!(get_channel._id.as_str(), first_channel._id.as_str());
        assert!(get_channel.subscribers.contains(&user.clone().into()));

        // Try to subscribe to a channel the user is already subscribed to
        match helper.subscribe_to_channel(user.get_token(), first_channel._id.as_str()).await {
            Ok(_) => panic!("Subscribing to a channel already subscribed to should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Subscribing to a channel already subscribed to should 404"
            ),
        };

        // Try to unsubscribe from a channel that doesn't exist
        match helper.unsubscribe_from_channel(user.get_token(), FAKE_MONGO_ID).await {
            Ok(_) => panic!("Unsubscribing from a non-existent channel should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Unsubscribing from a chat channel that doesn't exist should 404"
            ),
        };

        // Unsubscribe from a channel
        let unsubscribed_channel = helper
            .unsubscribe_from_channel(user.get_token(), third_channel._id.as_str())
            .await
            .expect("Failed to unsubscribe from another users chat channel");
        assert!(!unsubscribed_channel.subscribers.contains(&user.clone().into()));

        // Try to unsubscribe from a channel the user is not in
        match helper.unsubscribe_from_channel(user.get_token(), third_channel._id.as_str()).await {
            Ok(_) => panic!("Unsubscribing from a channel a user is not in should fail"),
            Err((status_code, _msg)) => assert_eq!(
                status_code,
                StatusCode::NOT_FOUND,
                "Unsubscribing from a channel a user is not in should 404"
            ),
        };

        // Try to unsubscribe from an owned channel, which should fail
        match helper.unsubscribe_from_channel(user.get_token(), first_channel._id.as_str()).await {
            Ok(_) => panic!("Unsubscribing from an owned channel should fail"),
            Err((status_code, _msg)) => assert_eq!(status_code, StatusCode::NOT_FOUND, "Unsubscribing from an owned channel should 404"),
        };

        // List all channels with no query params
        let all_channels = helper
            .list_channels(user.get_token(), "")
            .await
            .expect("Failed to list all chat channels");
        assert_eq!(all_channels.len(), 3);

        // List only my channels
        let my_channels = helper
            .list_channels(user.get_token(), "?my_channels=true")
            .await
            .expect("Failed to list channels filtered to ones owned by the requester");
        assert_eq!(my_channels.len(), 2);
        assert_eq!(my_channels[0].owner_id, user.user_id);
        assert_eq!(my_channels[1].owner_id, user.user_id);

        // List only other channels
        let other_channels = helper
            .list_channels(user.get_token(), "?my_channels=false")
            .await
            .expect("Failed to list channels owned by users other than the requester");
        assert_eq!(other_channels.len(), 1);
        assert_eq!(other_channels[0].owner_id, user_two.user_id);

        // List subscribed channels, include "my_channels" here as the user is currently only subscribed to their own channels
        let subscribed = helper
            .list_channels(user.get_token(), "?subscribed=true&my_channels=true")
            .await
            .expect("Failed to list channels the requester subscribes to");
        assert_eq!(subscribed.len(), 2);
        assert!(subscribed[0].subscribers.contains(&user.clone().into()));
        assert!(subscribed[1].subscribers.contains(&user.clone().into()));

        // List unsubscribed channels
        let unsubscribed = helper
            .list_channels(user.get_token(), "?subscribed=false")
            .await
            .expect("Failed to list channels the requester is not subscribed to");
        assert_eq!(unsubscribed.len(), 1);
        assert!(!unsubscribed[0].subscribers.contains(&user.clone().into()));

        // TODO: Delete channel
        // TODO: Try to delete a channel not owned by me
    }

    #[tokio::test]
    async fn chat_messages_basic() {
        let helper = TestHelper::init().await;
        let addr = &helper.address;

        let chat_helper = ChatHelper::setup_chat(&helper, 2).await;
        let user_one = chat_helper.users.get(0).unwrap();
        let user_two = chat_helper.users.get(1).unwrap();
        let channel_one_id = chat_helper.channels[0]._id.as_str();
        let channel_two_id = chat_helper.channels[1]._id.as_str();

        // Subscribe to the first channel with the second user
        helper
            .subscribe_to_channel(user_two.get_token(), channel_one_id)
            .await
            .expect("Failed to subscribe to another users chat channel");

        // Open a websocket connection with the first user for chatting
        let (mut first_socket, _response) =
            tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, user_one.get_token()))
                .await
                .expect("Failed to open a ws connection with first user");

        // Open a websocket connection with the second user for chatting
        let (mut second_socket, _second_response) =
            tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, user_two.get_token()))
                .await
                .expect("Failed to open a ws connection with second user");

        // ----------------------------------
        // Test receiving a broadcast

        // Create a message as the first user
        let message_data: WebSocketRequest = CreateMessageSchema {
            channel_id: channel_one_id.to_string(),
            contents: "Test Message".to_owned(),
            reply_to: None,
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &message_data).await;

        // After the first user creates a message, both users should receive it as a broadcast
        let chat_message = helper
            .receive_chat_message(&mut first_socket)
            .await
            .expect("Failed to receive a chat message after sending one");
        assert_eq!(chat_message.channel_id.as_str(), channel_one_id);
        assert_eq!(chat_message.author_id, user_one.user_id);
        assert_eq!(chat_message.contents.as_str(), "Test Message");
        assert_eq!(chat_message.reply_to, None);
        assert_eq!(chat_message.reactions.len(), 0);
        assert_eq!(chat_message.pinned, false);
        assert_eq!(chat_message.atomic_id, 1);
        assert_eq!(chat_message.created_at, chat_message.updated_at);

        let chat_message_user_two = helper
            .receive_chat_message(&mut second_socket)
            .await
            .expect("Failed to receive a chat message after one was sent in a subscribed channel");
        assert_eq!(chat_message_user_two, chat_message);

        // ----------------------------------
        // Test not receiving a broadcast when a message is sent in a channel a user is not a part of

        // Send a chat message as the second user to a channel only they are subscribed in
        let user_two_unique_message: WebSocketRequest = CreateMessageSchema {
            channel_id: channel_two_id.to_string(),
            contents: "Secret Message".to_owned(),
            reply_to: None,
        }
        .into();
        helper.send_websocket_request(&mut second_socket, &user_two_unique_message).await;

        // Receive a message as the second user to clear out their socket
        let user_two_only_msg = helper
            .receive_chat_message(&mut second_socket)
            .await
            .expect("Failed to receive a chat message when one was expected");
        assert_eq!(user_two_only_msg.author_id.as_str(), user_two.user_id);

        // Send a message as the first user in a channel both users are in, just to generate a
        // broadcast for themselves
        let message_data: WebSocketRequest = CreateMessageSchema {
            channel_id: channel_one_id.to_string(),
            contents: "Another message from me".to_owned(),
            reply_to: None,
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &message_data).await;

        // Receive a message as the second user again to clear their socket
        helper
            .receive_chat_message(&mut second_socket)
            .await
            .expect("Failed to receive a chat message when one was expected");

        // Receive a message as the first user, verify that this is the message they just sent
        // and is not the message the second user sent in their channel to themselves. The
        // websocket is a FIFO queue so this means they did not get the first broadcast
        let user_one_message = helper
            .receive_chat_message(&mut first_socket)
            .await
            .expect("Failed to receive a chat message when one was expected");
        assert_eq!(user_one_message.channel_id.as_str(), channel_one_id);

        // Assert that the second message on the first channel has an atomic ID of 2
        assert_eq!(user_one_message.atomic_id, 2);

        // Get the first channel, assert that its most recent message ID has been updated
        let updated_first_channel = helper
            .get_channel_by_id(user_one.get_token(), channel_one_id)
            .await
            .expect("Failed to get a chat channel by ID");
        assert_eq!(updated_first_channel.most_recent_message_id, 2);

        // ----------------------------------
        // Test unauthorized message use and garbage data

        // Try to send a message to a channel that does not exist
        let message_data_bad_channel: WebSocketRequest = CreateMessageSchema {
            channel_id: FAKE_MONGO_ID.to_string(),
            contents: "Bad Message".to_owned(),
            reply_to: None,
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &message_data_bad_channel).await;
        match helper.receive_chat_message(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError after sending a chat message to a channel that doesn't exist"),
            Err(e) => assert_eq!(e.status_code, 404),
        }

        // Try to send a message to a channel the user is not a subscriber of
        let unauthorized_message: WebSocketRequest = CreateMessageSchema {
            channel_id: channel_two_id.to_string(),
            contents: "Bad Message".to_owned(),
            reply_to: None,
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &unauthorized_message).await;
        match helper.receive_chat_message(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError after sending a chat message to a channel that the user is not subscribed to"),
            Err(e) => assert_eq!(e.status_code, 400),
        }

        // Send garbage data, assert that we get a 400 back
        helper
            .send_arbitrary_data(&mut first_socket, "This cannot be deserialized".to_owned())
            .await;
        match helper.receive_chat_message(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError after sending arbitrary text that cannot be deserialized"),
            Err(e) => assert_eq!(e.status_code, 400),
        }

        // ----------------------------------
        // Message Editing
        // Try to edit a message that does not exist
        let edit_nonexistent_message_schema: WebSocketRequest = EditMessageSchema {
            message_id: FAKE_MONGO_ID.to_string(),
            contents: Some("foo".to_string()),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &edit_nonexistent_message_schema).await;
        match helper.receive_chat_message(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebsocketError after trying to edit a message which does not exist"),
            Err(e) => assert_eq!(e.status_code, 404),
        }

        // Try to edit somebody else's message
        let edit_other_message_schema: WebSocketRequest = EditMessageSchema {
            message_id: user_two_only_msg.id.clone(),
            contents: Some("foo".to_string()),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &edit_other_message_schema).await;
        match helper.receive_chat_message(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebsocketError after trying to edit a message which belongs to somebody else"),
            Err(e) => assert_eq!(e.status_code, 403),
        }

        // Edit a message
        let edit_message_schema: WebSocketRequest = EditMessageSchema {
            message_id: chat_message.id.clone(),
            contents: Some("edited message contents".to_string()),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &edit_message_schema).await;
        let edited_message = helper
            .receive_chat_message(&mut first_socket)
            .await
            .expect("Failed to edit a chat message");
        assert_eq!(edited_message.contents.as_str(), "edited message contents");
    }

    #[tokio::test]
    async fn chat_state() {
        let helper = TestHelper::init().await;
        let addr = &helper.address;

        let chat_helper = ChatHelper::setup_chat(&helper, 2).await;
        let token = chat_helper.users.get(0).unwrap().get_token();
        let second_token = chat_helper.users.get(1).unwrap().get_token();
        let channel_one_id = chat_helper.channels[0]._id.as_str();
        let channel_two_id = chat_helper.channels[1]._id.as_str();

        // Subscribe to the first channel with the second user
        helper
            .subscribe_to_channel(second_token, channel_one_id)
            .await
            .expect("Failed to subscribe to another users chat channel");

        // Open a websocket connection with the first user for chatting
        let (mut first_socket, _response) = tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, token))
            .await
            .expect("Failed to open a ws connection with first user");

        // Open a websocket connection with the second user for chatting
        let (mut second_socket, _second_response) =
            tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, second_token))
                .await
                .expect("Failed to open a ws connection with second user");

        // Send some messages as the second user
        for n in 0..20 {
            let message_data: WebSocketRequest = CreateMessageSchema {
                channel_id: channel_one_id.to_string(),
                contents: format!("Chat message {}", n),
                reply_to: None,
            }
            .into();
            helper.send_websocket_request(&mut second_socket, &message_data).await;
        }

        // Read all generated messages as user-1 to clear the socket
        for _ in 0..20 {
            helper
                .receive_chat_message(&mut first_socket)
                .await
                .expect("Failed to receive a chat message when one was expected");
        }

        // Request messages from a channel that does not exist
        let request_invalid_channel: WebSocketRequest = RequestMessagesSchema {
            message_count: 25,
            atomic_message_id: 1,
            channel_id: FAKE_MONGO_ID.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_invalid_channel).await;
        match helper.receive_chat_state(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError when requesting chat state for a channel that doesn't exist"),
            Err(e) => assert_eq!(e.status_code, 404),
        }

        // Request messages from a channel the user is not subscribed to
        let request_invalid_channel: WebSocketRequest = RequestMessagesSchema {
            message_count: 25,
            atomic_message_id: 1,
            channel_id: channel_two_id.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_invalid_channel).await;
        match helper.receive_chat_state(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError when requesting chat state for a channel that the user is not subscribed to"),
            Err(e) => assert_eq!(e.status_code, 400),
        }

        // Try to request too many messages at once
        let request_too_many_messages: WebSocketRequest = RequestMessagesSchema {
            message_count: 100,
            atomic_message_id: 1,
            channel_id: channel_one_id.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_too_many_messages).await;
        match helper.receive_chat_state(&mut first_socket).await {
            Ok(_) => panic!("Should receive a WebSocketError when requesting too many chat messages at once"),
            Err(e) => assert_eq!(e.status_code, 400),
        }

        // Request 5 chat messages starting at some arbitrary message, assert we get the right ones back
        let request_some_messages: WebSocketRequest = RequestMessagesSchema {
            message_count: 5,
            atomic_message_id: 15,
            channel_id: channel_one_id.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_some_messages).await;
        let some_messages = helper
            .receive_chat_state(&mut first_socket)
            .await
            .expect("Failed to get some chat messages");
        assert_eq!(some_messages.len(), 5);
        for n in 0usize..5usize {
            let id_should_be = (11 + n) as i64;
            assert_eq!(some_messages[n].atomic_id, id_should_be);
        }

        // Request 10 chat messages when only two can possibly be returned
        let request_some_messages: WebSocketRequest = RequestMessagesSchema {
            message_count: 10,
            atomic_message_id: 2,
            channel_id: channel_one_id.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_some_messages).await;
        let messages_we_can_get = helper
            .receive_chat_state(&mut first_socket)
            .await
            .expect("Failed to get some chat messages");
        assert_eq!(messages_we_can_get.len(), 2);
        assert_eq!(messages_we_can_get[0].atomic_id, 1);
        assert_eq!(messages_we_can_get[1].atomic_id, 2);

        // Request 10 chat messages starting at an id that does not exist, we should get the 10 most recent messages
        let request_some_messages: WebSocketRequest = RequestMessagesSchema {
            message_count: 10,
            atomic_message_id: 1000,
            channel_id: channel_one_id.to_string(),
        }
        .into();
        helper.send_websocket_request(&mut first_socket, &request_some_messages).await;
        let most_recent_messages = helper
            .receive_chat_state(&mut first_socket)
            .await
            .expect("Failed to get some chat messages");
        assert_eq!(most_recent_messages.len(), 10);
    }

    #[tokio::test]
    async fn chat_message_order() {
        // Rapidly generates 1000 messages, make sure that they are received in the correct order
        // randomize author in the generation, make sure that the broadcasts are received correctly?
        let helper = TestHelper::init().await;
        let addr = &helper.address;

        let chat_helper = ChatHelper::setup_chat(&helper, 2).await;
        let user = chat_helper.users.get(0).unwrap();
        let user_two = chat_helper.users.get(1).unwrap();

        let channel_one_id = chat_helper.channels[0]._id.as_str();

        // Subscribe to the first channel with the second user
        helper
            .subscribe_to_channel(user_two.get_token(), channel_one_id)
            .await
            .expect("Failed to subscribe to another users chat channel");

        // Open a websocket connection with the first user for chatting
        let (mut first_socket, _response) = tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, user.get_token()))
            .await
            .expect("Failed to open a ws connection with first user");

        // Open a websocket connection with the second user for chatting
        let (mut second_socket, _second_response) =
            tokio_tungstenite::connect_async(format!("ws://{}/api/chat/ws?auth_token={}", addr, user_two.get_token()))
                .await
                .expect("Failed to open a ws connection with second user");

        // Quickly make 100 messages
        for n in 0..100 {
            let message_data: WebSocketRequest = CreateMessageSchema {
                channel_id: channel_one_id.to_string(),
                contents: format!("Chat message {}", n),
                reply_to: None,
            }
            .into();
            helper.send_websocket_request(&mut second_socket, &message_data).await;
        }

        // Receive messages, verify that they're received in order
        for n in 0..100 {
            let chat_message = helper
                .receive_chat_message(&mut first_socket)
                .await
                .expect("Failed to receive a chat message when one was expected");
            assert_eq!(chat_message.atomic_id, n + 1);
            assert_eq!(chat_message.author_id, user_two.user_id);
        }
    }
}
