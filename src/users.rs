use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct Users {
    pub username: String,
    pub password: String,
    pub role: Vec<String>,
}

