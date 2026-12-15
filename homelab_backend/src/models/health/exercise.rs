use serde::{Deserialize, Serialize};

use crate::models::deserialize_id;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum BodyParts {
    Chest,
    UpperBack,
    LowerBack,
    Shoulders,
    Biceps,
    Triceps,
    Abs,
    // Some of these overlap or are specific areas of a more generic area here ("thighs" are a
    // subsection of "legs"), but this overlap is here for convenience
    Legs,
    Thighs,
    Hamstrings,
    Calves,
    Glutes,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Exercise {
    #[serde(rename = "_id", deserialize_with = "deserialize_id")]
    pub id: String,
    pub slug: String,
    pub name: String,
    pub user_id: String,
    pub body_part: BodyParts,
}
