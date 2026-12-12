use axum::{Router};

use crate::routes::routes;

mod routes;
mod db;

#[tokio::main]
async fn main() {
    let pool = db::connect("sqlite://app.db")
            .await
            .expect("failed to open database");
    
    let app = routes()
        .merge(db::db_router())
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8000")
            .await
            .unwrap();
    axum::serve(listener, app).await.unwrap();
}