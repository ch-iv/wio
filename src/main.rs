use axum::{
    Json, Router,
    extract::{State, Extension},
    http::StatusCode,
    middleware::from_fn,
    response::Html,
    routing::{get, post},
};
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

mod error;
mod models;
mod middleware;

use error::AppError;
use models::{CreatePage, CreateUser, Page, User};
use middleware::subdomain_handler;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite:users.db")
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let app = Router::new()
        .route("/", get(root))
        .route("/users", post(create_user))
        .route("/users", get(get_users))
        .route("/pages", post(create_page))
        .layer(from_fn(subdomain_handler))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;

    axum::serve(listener, app).await?;

    Ok(())
}

async fn root(
    State(pool): State<SqlitePool>,
    Extension(subdomain): Extension<String>,
) -> Result<Html<String>, AppError> {
    if subdomain.eq("localhost:3000") {
        return Ok(Html(String::from("Welcome to Wio!")));
    }

    let page = sqlx::query_as::<_, Page>(
        "SELECT name, user_id, content FROM pages WHERE name = ?",
    )
    .bind(&subdomain)
    .fetch_one(&pool)
    .await?;

    Ok(Html(page.content))
}

async fn create_user(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let id = sqlx::query("INSERT INTO users (username) VALUES (?)")
        .bind(&payload.username)
        .execute(&pool)
        .await?;

    let user = User {
        id: id.last_insert_rowid(),
        username: payload.username,
    };

    Ok((StatusCode::CREATED, Json(user)))
}

async fn get_users(
    State(pool): State<SqlitePool>,
) -> Result<(StatusCode, Json<Vec<User>>), AppError> {
    let users = sqlx::query_as::<_, User>("SELECT id, username FROM users")
        .fetch_all(&pool)
        .await?;

    Ok((StatusCode::OK, Json(users)))
}

async fn create_page(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreatePage>,
) -> Result<(StatusCode, Json<Page>), AppError> {
    sqlx::query(
        "INSERT OR REPLACE INTO pages (name, user_id, content) VALUES (?, ?, ?)",
    )
    .bind(&payload.name)
    .bind(&payload.user_id)
    .bind(&payload.content)
    .execute(&pool)
    .await?;

    let page = sqlx::query_as::<_, Page>(
        "SELECT name, user_id, content FROM pages WHERE name = ?",
    )
    .bind(&payload.name)
    .fetch_one(&pool)
    .await?;

    Ok((StatusCode::CREATED, Json(page)))
}