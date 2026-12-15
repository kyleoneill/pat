use serde::{Deserialize, Serialize};

use crate::models::health::{ExerciseAmount, exercise::BodyParts};

#[derive(Serialize, Deserialize)]
pub struct CreateExerciseSchema {
    pub slug: String,
    pub name: String,
    pub body_part: BodyParts,
}

#[derive(Serialize, Deserialize)]
pub struct CreateExerciseGroupSchema {
    pub slug: String,
    pub name: String,
    pub exercises: Vec<ExerciseAmount>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateWorkoutSchema {
    pub exercises: Vec<ExerciseAmount>,
    pub workout_length: Option<i64>,
}
