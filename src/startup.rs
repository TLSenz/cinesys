use crate::controller::health_check;
use axum::routing::get;
use axum::serve::Serve;
use axum::{Router, serve};
use sqlx::PgPool;
use tokio::net::TcpListener;

pub async fn startup(
    listener: TcpListener,
    pg_pool: PgPool,
) -> Result<Serve<TcpListener, Router, Router>, std::io::Error> {
    // Create app with database connection pool as state
    let app = Router::new()
        .route("/", get(health_check))
        .with_state(pg_pool);

    let server = serve(listener, app);

    Ok(server)
}
