// TNI-DIWAS — Main Server Entry Point
// Digital Systems Command, Tentara Nasional Indonesia

use anyhow::Result;
use axum::{Router, routing::get};
use std::net::SocketAddr;
use tokio::signal;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use diwas_core::{DiwasContext, ClassificationLevel, OperationalRegion, init_system};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize structured logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "tni_diwas=debug,tower_http=info".into()),
        ))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let ctx = DiwasContext::new(
        OperationalRegion::Maritime,
        ClassificationLevel::Secret,
    );

    init_system(&ctx).await?;

    let app = Router::new()
        .route("/health",       get(health_handler))
        .route("/api/v1/isr",   get(diwas_core::api::isr::list_feeds))
        .route("/api/v1/fusion",get(diwas_core::api::fusion::status))
        .route("/api/v1/ar",    get(diwas_core::api::ar::overlay_config))
        .route("/ws/sentinel",  get(diwas_core::api::ws::sentinel_socket))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8443));
    tracing::info!("TNI-DIWAS server listening on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    Ok(())
}

async fn health_handler() -> &'static str {
    "TNI-DIWAS OPERATIONAL"
}

async fn shutdown_signal() {
    signal::ctrl_c().await.expect("failed to listen for ctrl+c");
    tracing::info!("Shutdown signal received — TNI-DIWAS halting");
}
