pub mod exercise;
pub mod exercise_group;
pub mod health_db;
pub mod validation;
pub mod workout;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ExerciseAmount {
    pub exercise_id: String,
    pub sets: i64,
    pub reps: i64,
}
