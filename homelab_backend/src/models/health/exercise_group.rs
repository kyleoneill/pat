use serde::{Deserialize, Serialize};

use crate::models::{deserialize_id, health::ExerciseAmount};

/// A saved grouping of exercises so a user does not need to enter repeat set/rep info for
/// every workout.
#[derive(Serialize, Deserialize, Debug)]
pub struct ExerciseGroup {
    #[serde(rename = "_id", deserialize_with = "deserialize_id")]
    pub id: String,
    pub user_id: String,
    pub slug: String,
    pub name: String,
    pub exercises: Vec<ExerciseAmount>,
}
