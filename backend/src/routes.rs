use axum:: {routing::{get},Router};

use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::handlers::health::health;
use crate::state::AppState;


pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health));
    
    Router::new()
    .nest("/api", api)
    .layer(TraceLayer::new_for_http())
    .layer(CorsLayer::permissive())
    .with_state(state)       
}