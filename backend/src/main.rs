mod amap;
mod api;
mod auth;
mod config;
mod error;
mod oss;

use axum::{
    routing::{get, post},
    Router,
};
use tower_http::cors::CorsLayer;
use tracing_subscriber::EnvFilter;

use auth::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cfg = config::Config::from_env();
    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.database_url)
        .await
        .expect("连接 MySQL 失败，请检查 DATABASE_URL");
    sqlx::migrate!("migrations").run(&pool).await.expect("执行迁移失败");

    let state = AppState {
        pool,
        jwt_secret: cfg.jwt_secret.clone(),
        cfg,
    };

    let app = Router::new()
        // 认证
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        // 店单
        .route("/api/lists", get(api::my_lists).post(api::create_list))
        .route("/api/lists/join", post(api::join_list))
        .route("/api/lists/:id/restaurants", get(api::list_restaurants).post(api::create_restaurant))
        // 饭店
        .route("/api/restaurants/:id", get(api::restaurant_detail))
        .route("/api/restaurants/:id/reviews", post(api::add_review))
        .route("/api/restaurants/:id/photos", post(api::add_photo))
        // 工具
        .route("/api/amap/resolve", get(amap::resolve))
        .route("/api/oss/presign", post(oss::presign))
        .route("/api/me/stats", get(api::my_stats))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    tracing::info!("寻味后端启动于 http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
