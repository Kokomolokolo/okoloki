use std::str::FromStr;

use axum::{Json, Router, extract::State, response::Response, routing::{get, post}};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

// connect to db
pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?.create_if_missing(true);
    let pool = SqlitePool::connect_with(options).await?;

    sqlx::query("
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY,
            username VARCHAR(50) NOT NULL,
            password DECIMAL(10, 3) NOT NULL
        );",
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub fn db_router() -> Router<SqlitePool> {
    Router::new()
        .route("/get_entries", get(get_entries))
    //.route("/post_entry", post(post_entry))
        
}

// get all entries

#[derive(serde::Serialize, sqlx::FromRow)]
struct Entry {
    id: i64,
    username: String,
    password: String,
}

async fn get_entries(State(pool): State<SqlitePool>) -> Json<Vec<Entry>>{
    let result = sqlx::query_as("SELECT * FROM scores_eoto")
        .fetch_all(&pool)
        .await
        .unwrap();
    Json(result)
}

// post test entry
async fn post_entry(State(pool): State<SqlitePool>, Json(entry): Json<Entry>) -> &'static str{
    sqlx::query("INSERT INTO users (name, score) VALUES (?, ?)")
            .bind(entry.username)
            .bind(entry.password)
            .execute(&pool)
            .await
            .unwrap();
    "saved"
    //Json(Response::new("saved"))
}
