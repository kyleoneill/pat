use crate::models::health::{ExerciseAmount, exercise::Exercise, exercise_group::ExerciseGroup, workout::Workout};
use crate::testing::TestHelper;
use axum::http::StatusCode;
use serde_json::{Value, json};

impl TestHelper {
    // -------------------------------------------------------------------------------------------------
    // Section: Exercise
    pub async fn create_exercise(&self, token: &str, slug: &str, name: &str, body_part: &str) -> Result<Exercise, (StatusCode, String)> {
        let data = json!({"slug": slug, "name": name, "body_part": body_part});
        self.post_request("/health/exercise", data, Some(token)).await
    }

    pub async fn list_exercises(&self, token: &str) -> Result<Vec<Exercise>, (StatusCode, String)> {
        self.get_request("/health/exercise", token).await
    }

    pub async fn get_exercise(&self, token: &str, exercise_id: &str) -> Result<Exercise, (StatusCode, String)> {
        let path = format!("/health/exercise/{exercise_id}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn update_exercise(&self, token: &str, exercise_id: &str, update_data: Value) -> Result<Exercise, (StatusCode, String)> {
        let path = format!("/health/exercise/{exercise_id}");
        self.put_request(path.as_str(), update_data, token).await
    }

    pub async fn delete_exercise(&self, token: &str, exercise_id: &str) -> Result<(), (StatusCode, String)> {
        let path = format!("/health/exercise/{exercise_id}");
        self.delete_request(path.as_str(), token).await
    }

    // -------------------------------------------------------------------------------------------------
    // Section: Exercise Group
    pub async fn create_exercise_group(
        &self,
        token: &str,
        slug: &str,
        name: &str,
        exercises: Vec<ExerciseAmount>,
    ) -> Result<ExerciseGroup, (StatusCode, String)> {
        let data = json!({"slug": slug, "name": name, "exercises": exercises});
        self.post_request("/health/exercise_group", data, Some(token)).await
    }

    pub async fn list_exercise_groups(&self, token: &str) -> Result<Vec<ExerciseGroup>, (StatusCode, String)> {
        self.get_request("/health/exercise_group", token).await
    }

    pub async fn get_exercise_group(&self, token: &str, exercise_group_id: &str) -> Result<ExerciseGroup, (StatusCode, String)> {
        let path = format!("/health/exercise_group/{exercise_group_id}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn update_exercise_group(
        &self,
        token: &str,
        exercise_group_id: &str,
        update_data: Value,
    ) -> Result<ExerciseGroup, (StatusCode, String)> {
        let path = format!("/health/exercise_group/{exercise_group_id}");
        self.put_request(path.as_str(), update_data, token).await
    }

    pub async fn delete_exercise_group(&self, token: &str, exercise_group_id: &str) -> Result<(), (StatusCode, String)> {
        let path = format!("/health/exercise_group/{exercise_group_id}");
        self.delete_request(path.as_str(), token).await
    }

    // -------------------------------------------------------------------------------------------------
    // Section: Workout
    pub async fn create_workout(
        &self,
        token: &str,
        exercises: Vec<ExerciseAmount>,
        workout_length: Option<i64>,
    ) -> Result<Workout, (StatusCode, String)> {
        let mut data = json!({"exercises": exercises});
        if let Some(len) = workout_length {
            data["workout_length"] = Value::Number(serde_json::Number::from(len));
        }
        self.post_request("/health/workout", data, Some(token)).await
    }

    pub async fn list_workouts(&self, token: &str) -> Result<Vec<Workout>, (StatusCode, String)> {
        self.get_request("/health/workout", token).await
    }

    pub async fn get_workout(&self, token: &str, workout_id: &str) -> Result<Workout, (StatusCode, String)> {
        let path = format!("/health/workout/{workout_id}");
        self.get_request(path.as_str(), token).await
    }

    pub async fn update_workout(&self, token: &str, workout_id: &str, update_data: Value) -> Result<Workout, (StatusCode, String)> {
        let path = format!("/health/workout/{workout_id}");
        self.put_request(path.as_str(), update_data, token).await
    }

    pub async fn delete_workout(&self, token: &str, workout_id: &str) -> Result<(), (StatusCode, String)> {
        let path = format!("/health/workout/{workout_id}");
        self.delete_request(path.as_str(), token).await
    }
}
