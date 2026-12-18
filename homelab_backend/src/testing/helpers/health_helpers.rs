use crate::models::health::{ExerciseAmount, exercise::Exercise, exercise_group::ExerciseGroup, workout::Workout};
use crate::testing::{
    TestHelper,
    helpers::{delete_request, get_request, post_request, put_request},
};
use axum::http::StatusCode;
use serde_json::{Value, json};

// -------------------------------------------------------------------------------------------------
// Section: Exercise
pub async fn create_exercise(
    test_helper: &TestHelper,
    token: &str,
    slug: &str,
    name: &str,
    body_part: &str,
) -> Result<Exercise, (StatusCode, String)> {
    let data = json!({"slug": slug, "name": name, "body_part": body_part});
    post_request(test_helper, "/health/exercise", data, Some(token)).await
}

pub async fn list_exercises(test_helper: &TestHelper, token: &str) -> Result<Vec<Exercise>, (StatusCode, String)> {
    get_request(test_helper, "/health/exercise", token).await
}

pub async fn get_exercise(test_helper: &TestHelper, token: &str, exercise_id: &str) -> Result<Exercise, (StatusCode, String)> {
    let path = format!("/health/exercise/{exercise_id}");
    get_request(test_helper, path.as_str(), token).await
}

pub async fn update_exercise(test_helper: &TestHelper, token: &str, exercise_id: &str, update_data: Value) -> Result<Exercise, (StatusCode, String)> {
    let path = format!("/health/exercise/{exercise_id}");
    put_request(test_helper, path.as_str(), update_data, token).await
}

pub async fn delete_exercise(test_helper: &TestHelper, token: &str, exercise_id: &str) -> Result<(), (StatusCode, String)> {
    let path = format!("/health/exercise/{exercise_id}");
    delete_request(test_helper, path.as_str(), token).await
}

// -------------------------------------------------------------------------------------------------
// Section: Exercise Group
pub async fn create_exercise_group(
    test_helper: &TestHelper,
    token: &str,
    slug: &str,
    name: &str,
    exercises: Vec<ExerciseAmount>,
) -> Result<ExerciseGroup, (StatusCode, String)> {
    let data = json!({"slug": slug, "name": name, "exercises": exercises});
    post_request(test_helper, "/health/exercise_group", data, Some(token)).await
}

pub async fn list_exercise_groups(test_helper: &TestHelper, token: &str) -> Result<Vec<ExerciseGroup>, (StatusCode, String)> {
    get_request(test_helper, "/health/exercise_group", token).await
}

pub async fn get_exercise_group(test_helper: &TestHelper, token: &str, exercise_group_id: &str) -> Result<ExerciseGroup, (StatusCode, String)> {
    let path = format!("/health/exercise_group/{exercise_group_id}");
    get_request(test_helper, path.as_str(), token).await
}

pub async fn update_exercise_group(
    test_helper: &TestHelper,
    token: &str,
    exercise_group_id: &str,
    update_data: Value,
) -> Result<ExerciseGroup, (StatusCode, String)> {
    let path = format!("/health/exercise_group/{exercise_group_id}");
    put_request(test_helper, path.as_str(), update_data, token).await
}

pub async fn delete_exercise_group(test_helper: &TestHelper, token: &str, exercise_group_id: &str) -> Result<(), (StatusCode, String)> {
    let path = format!("/health/exercise_group/{exercise_group_id}");
    delete_request(test_helper, path.as_str(), token).await
}

// -------------------------------------------------------------------------------------------------
// Section: Workout
pub async fn create_workout(
    test_helper: &TestHelper,
    token: &str,
    exercises: Vec<ExerciseAmount>,
    workout_length: Option<i64>,
) -> Result<Workout, (StatusCode, String)> {
    let mut data = json!({"exercises": exercises});
    if let Some(len) = workout_length {
        data["workout_length"] = Value::Number(serde_json::Number::from(len));
    }
    post_request(test_helper, "/health/workout", data, Some(token)).await
}

pub async fn list_workouts(test_helper: &TestHelper, token: &str) -> Result<Vec<Workout>, (StatusCode, String)> {
    get_request(test_helper, "/health/workout", token).await
}

pub async fn get_workout(test_helper: &TestHelper, token: &str, workout_id: &str) -> Result<Workout, (StatusCode, String)> {
    let path = format!("/health/workout/{workout_id}");
    get_request(test_helper, path.as_str(), token).await
}

pub async fn update_workout(test_helper: &TestHelper, token: &str, workout_id: &str, update_data: Value) -> Result<Workout, (StatusCode, String)> {
    let path = format!("/health/workout/{workout_id}");
    put_request(test_helper, path.as_str(), update_data, token).await
}

pub async fn delete_workout(test_helper: &TestHelper, token: &str, workout_id: &str) -> Result<(), (StatusCode, String)> {
    let path = format!("/health/workout/{workout_id}");
    delete_request(test_helper, path.as_str(), token).await
}
