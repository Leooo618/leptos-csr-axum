use axum::{Router, http::Method};
use common::{get_server_ip, get_server_port};
use server::{db::init_database, todo};
use tower_http::cors::{Any, CorsLayer};

#[tokio::main]
async fn main() {
    let pool = match init_database().await {
        Ok(pool) => pool,
        Err(e) => {
            panic!("Error initializing database: {:?}", e)
        }
    };

    let cors = CorsLayer::new()
        .allow_headers(Any)
        .allow_methods([Method::POST])
        .allow_origin([
            "http://localhost:8080".parse().unwrap(),
            "http://127.0.0.1:8080".parse().unwrap(),
        ]);

    let app = Router::new()
        .merge(todo::router())
        .with_state(pool)
        .layer(cors);

    let listener = tokio::net::TcpListener::bind((get_server_ip(), get_server_port()))
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}
