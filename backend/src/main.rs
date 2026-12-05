// axum crm api server

// start order read config -> connect to database -> migration 
// created the admin -> serve http server

mod config;
mod error;


// a pool is the something that manage the connection to the database and reuse it

// use jsonwebtoken::jwk::KeyOperations::UnwrapKey;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use crate:: config::Config;

#[tokio::main]
async fn main(){

    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info")))
        .init();
    let config = Config::from_env();

    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .expect("Failed to connect to the database");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run database migrations");

    tracing::info!("Database connected and migrations run successfully");

}