use serde::{Deserialize, Serialize};

use crate::models::{deserialize_id, health::ExerciseAmount};

#[derive(Serialize, Deserialize, Debug)]
pub struct Workout {
    #[serde(rename = "_id", deserialize_with = "deserialize_id")]
    pub id: String,
    pub user_id: String,
    pub date_time: i64,
    pub exercises: Vec<ExerciseAmount>,
    pub workout_length: Option<i64>, // in minutes
}
