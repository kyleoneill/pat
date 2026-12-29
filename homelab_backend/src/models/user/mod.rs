pub mod jwt;
pub mod user_db;
pub mod validation;

use mongodb::bson::Bson;

use super::deserialize_id;
use serde::{Deserialize, Deserializer, Serialize};

#[derive(Serialize, PartialEq, Debug)]
pub enum AuthLevel {
    User,
    Admin,
}

fn deserialize<'de, D>(deserializer: D) -> Result<AuthLevel, D::Error>
where
    D: Deserializer<'de>,
{
    let bson = Bson::deserialize(deserializer)?;
    if let Bson::Int64(value) = bson {
        Ok(AuthLevel::from(value))
    } else {
        Err(serde::de::Error::custom("Expected an Int64 while deserializing AuthLevel"))
    }
}

impl From<i64> for AuthLevel {
    fn from(value: i64) -> Self {
        match value {
            0 => Self::User,
            1 => Self::Admin,
            _ => panic!("Unsupported value when converting an i64 to an AuthLevel"),
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct User {
    #[serde(rename = "_id", deserialize_with = "deserialize_id")]
    id: String,
    pub username: String,
    pub nickname: String,
    pub password: String,
    #[serde(deserialize_with = "deserialize")]
    pub auth_level: AuthLevel,
    pub salt: String,
}

impl User {
    // TODO: Does this collide with the get_id from the MongoModel impl?
    //       That impl is private and this is public, so maybe not?
    pub fn get_id(&self) -> String {
        self.id.clone()
    }

    pub fn has_default_nickname(&self) -> bool {
        self.username == self.nickname
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ReturnUser {
    pub id: String,
    pub nickname: String,
    pub username: String,
}

impl From<User> for ReturnUser {
    fn from(value: User) -> Self {
        Self {
            id: value.get_id(),
            nickname: value.nickname,
            username: value.username,
        }
    }
}
