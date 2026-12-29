#![allow(dead_code)]

mod chat_testing;
mod games_testing;
mod health_testing;
mod helpers;
mod log_testing;
mod reminder_testing;
mod user_testing;

use crate::{app::generate_app, db::db_setup, models::user::ReturnUser, tasks::task_manager::TaskManager};

use axum::body::Body;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use mongodb::{
    Collection, Database,
    bson::{Document, doc},
};
use serde::Serialize;
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;

// This ID is almost guaranteed to never exist :)
const FAKE_MONGO_ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaa";

pub struct TestHelper {
    pub client: Client<HttpConnector, Body>,
    pub address: SocketAddr,
    pub database: Database,
    pub task_manager: Arc<Mutex<TaskManager>>,
}

impl TestHelper {
    pub async fn init() -> Self {
        let connection_string = dotenv!("CONNECTION_STRING").to_owned();
        let database = db_setup::initialize_database_handle(connection_string, "test_db").await;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (app, task_manager) = generate_app(database.clone()).await;
        tokio::spawn(async move {
            axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
                .await
                .unwrap()
        });
        let client = Client::builder(hyper_util::rt::TokioExecutor::new()).build_http();
        let helper = Self {
            client,
            address,
            database,
            task_manager,
        };
        helper.wipe_database().await;
        helper
    }

    pub async fn wipe_database(&self) {
        // Get all collections in the test database and wipe each of them
        let collections: Vec<String> = self
            .database
            .list_collection_names()
            .await
            .expect("Failed to get collection data while wiping database during test setup");
        for collection_name in collections {
            let collection: Collection<Document> = self.database.collection(collection_name.as_str());
            // An empty filter doc will grab all documents in the collection
            let _res = collection.delete_many(doc! {}).await;
        }
    }
}

#[derive(Clone)]
pub struct TestUser {
    pub token: String,
    pub username: String,
    // TODO: repeating fields like this is fine for now but we may want to just include a User in
    //       this struct with convenience methods to access data rather than duplicating repeatedly
    pub nickname: String,
    pub password: String,
    pub user_id: String,
}

impl TestUser {
    pub async fn new(test_helper: &TestHelper, username: Option<&str>, password: Option<&str>) -> Self {
        let actual_username = username.unwrap_or("default_username");
        let actual_password = password.unwrap_or("default_password");
        let token = test_helper.create_user(actual_username, actual_password).await.unwrap();
        let user = test_helper.get_user_me(token.as_str()).await.unwrap();
        Self {
            token,
            username: user.username,
            nickname: user.nickname,
            password: actual_password.to_string(),
            user_id: user.id,
        }
    }

    pub fn get_token(&self) -> &str {
        self.token.as_str()
    }
}

impl From<TestUser> for ReturnUser {
    fn from(value: TestUser) -> Self {
        Self {
            id: value.user_id,
            nickname: value.nickname,
            username: value.username,
        }
    }
}

#[allow(dead_code)]
fn json_bytes<T>(structure: T) -> Vec<u8>
where
    T: Serialize,
{
    let mut bytes: Vec<u8> = Vec::new();
    serde_json::to_writer(&mut bytes, &structure).unwrap();
    bytes
}
