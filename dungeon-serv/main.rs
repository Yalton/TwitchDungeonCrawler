use std::net::SocketAddr;
use std::time::Duration;

use axum::{error_handling::*, routing::*};
use axum::handler::HandlerWithoutStateExt;
use clap::Parser;
use tower_http::{cors::*, request_id::*, trace::*};
use tower_http::ServiceBuilderExt as _;
use tower_http::services::ServeDir;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;

use crate::handler::fallback;

mod handler;
mod middleware;
mod service;

/// Command-line arguments.
#[derive(Debug, Parser)]
struct Args {
    /// Bounded server port.
    #[arg(short, long, default_value_t = 3000)]
    port: u16,
    /// Database connection string.
    #[arg(short, long, default_value = "postgresql://usr:pwd@localhost:5432/db")]
    database: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    // Tracing.
    let env = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "serv=trace,tower_http=trace".into());
    let fmt = tracing_subscriber::fmt::layer().pretty().with_target(true);
    tracing_subscriber::registry().with(fmt).with(env).init();

    // Middleware.
    let error_layer = HandleErrorLayer::new(middleware::handle_box_error);
    let tracing_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().include_headers(true))
        .on_response(DefaultOnResponse::new().include_headers(true));
    let cors_layer = CorsLayer::permissive();

    let middlewares = tower::ServiceBuilder::default()
        .layer(cors_layer)
        .layer(error_layer)
        .timeout(Duration::from_secs(60))
        .compression()
        // .request_body_limit()
        .set_x_request_id(MakeRequestUuid)
        .layer(tracing_layer)
        .propagate_x_request_id();

    // Setup.
    let state = service::State::connect(&args.database).await?;
    let serve = ServeDir::new("./assets").not_found_service(fallback.into_service());
    let app = Router::default()
        .route("/", get(handler::status))
        .route("/account/up", post(handler::sign_up))
        .route("/account/in", post(handler::sign_in))
        .route("/account/out", post(handler::sign_out))
        .route("/download", get(handler::status))
        .route("/websocket", get(handler::websocket))
        .fallback_service(serve)
        .layer(middlewares)
        .with_state(state);

    // Listen.
    let addr = SocketAddr::from(([127, 0, 0, 1], args.port));
    tracing::info!(addr = addr.to_string(), "started listening",);
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
