use crate::models::reminder::{Category, Priority, Reminder, validation::UpdateReminderSchema};
use crate::testing::TestHelper;
use axum::http::StatusCode;
use serde_json::json;

impl TestHelper {
    pub async fn create_category(&self, token: &str, slug: &str, name: &str) -> Result<Category, (StatusCode, String)> {
        let data = json!({"slug": slug, "name": name});
        self.post_request("/reminders/category", data, Some(token)).await
    }

    pub async fn get_categories(&self, token: &str) -> Result<Vec<Category>, (StatusCode, String)> {
        self.get_request("/reminders/category", token).await
    }

    pub async fn delete_category_by_id(&self, token: &str, category_id: String) -> Result<(), (StatusCode, String)> {
        let path = format!("/reminders/category/{category_id}");
        self.delete_request(path.as_str(), token).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create_reminder(
        &self,
        token: &str,
        name: &str,
        description: &str,
        categories: Vec<String>,
        priority: Priority,
    ) -> Result<Reminder, (StatusCode, String)> {
        let data = json!({"name": name, "description": description, "categories": categories, "priority": priority});
        self.post_request("/reminders", data, Some(token)).await
    }

    pub async fn list_reminders(&self, token: &str, categories: Option<Vec<String>>) -> Result<Vec<Reminder>, (StatusCode, String)> {
        let built_uri = match categories {
            Some(filter_categories) => {
                let params = super::list_to_query_params("categories", filter_categories);
                format!("/reminders?{params}")
            }
            None => "/reminders".to_string(),
        };
        self.get_request(built_uri.as_str(), token).await
    }

    pub async fn update_reminder_helper(
        &self,
        token: &str,
        reminder_id: String,
        reminder_updates: UpdateReminderSchema,
    ) -> Result<Reminder, (StatusCode, String)> {
        let path = format!("/reminders/{reminder_id}");
        let data = json!(reminder_updates);
        self.put_request(path.as_str(), data, token).await
    }

    pub async fn delete_reminder_helper(&self, token: &str, reminder_id: String) -> Result<(), (StatusCode, String)> {
        let path = format!("/reminders/{reminder_id}");
        self.delete_request(path.as_str(), token).await
    }
}
