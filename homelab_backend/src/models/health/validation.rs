use serde::{Deserialize, Serialize};

use crate::models::health::{ExerciseAmount, exercise::BodyParts};

#[derive(Serialize, Deserialize)]
pub struct CreateExerciseSchema {
    pub slug: String,
    pub name: String,
    pub body_part: BodyParts,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateExerciseSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body_part: Option<BodyParts>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateExerciseGroupSchema {
    pub slug: String,
    pub name: String,
    pub exercises: Vec<ExerciseAmount>,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateExerciseGroupSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercises: Option<Vec<ExerciseAmount>>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateWorkoutSchema {
    pub exercises: Vec<ExerciseAmount>,
    pub workout_length: Option<i64>,
}

#[derive(Serialize, Deserialize)]
pub struct UpdateWorkoutSchema {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exercises: Option<Vec<ExerciseAmount>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workout_length: Option<i64>,
}
