use crate::models::log::Log;
use crate::testing::TestHelper;
use axum::http::StatusCode;

impl TestHelper {
    pub async fn get_logs_for_user(&self, token: &str) -> Result<Vec<Log>, (StatusCode, String)> {
        self.get_request("/logs", token).await
    }
}
