use serde::{Deserialize, Serialize};

#[derive(Deserialize, Clone)]
pub struct CreateUser {
    pub username: String,
}

#[derive(Serialize, Debug, sqlx::FromRow)]
pub struct User {
    pub id: i64,
    pub username: String,
}

#[derive(Deserialize, Clone)]
pub struct CreatePage {
    pub user_id: i64,
    pub name: String,
    pub content: String,
}

#[derive(Serialize, Debug, sqlx::FromRow)]
pub struct Page {
    pub name: String,
    pub user_id: i64,
    pub content: String,
}
