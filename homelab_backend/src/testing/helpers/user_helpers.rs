use axum::http::StatusCode;
use serde_json::json;

use crate::{
    models::user::{ReturnUser, validation::UpdateUserSchema},
    testing::TestHelper,
};

impl TestHelper {
    pub async fn create_user(&self, username: &str, password: &str) -> Result<String, (StatusCode, String)> {
        let data = json!({"username": username, "password": password});
        self.post_request("/users", data, None).await
    }

    pub async fn auth_user(&self, username: &str, password: &str) -> Result<String, (StatusCode, String)> {
        let data = json!({"username": username, "password": password});
        self.post_request("/users/auth", data, None).await
    }

    pub async fn update_user(&self, token: &str, update_data: UpdateUserSchema) -> Result<ReturnUser, (StatusCode, String)> {
        self.put_request("/users/me", update_data, token).await
    }

    pub async fn get_user_me(&self, token: &str) -> Result<ReturnUser, (StatusCode, String)> {
        self.get_request("/users/me", token).await
    }

    pub async fn delete_user_me(&self, token: &str) -> Result<(), (StatusCode, String)> {
        self.delete_request("/users/me", token).await
    }
}
