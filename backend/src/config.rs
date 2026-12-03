//setting reads from the environment variables and sets the default values if not found

use std::env;

// The setting that the server needed
pub struct Config {
    pub database_url: String,
    pub jwt_secret: String,
    pub port: u16,
    pub admin_email: String,
    pub admin_password: String,
    pub admin_name: String,
    pub static_dir: Option<String>,
}

// funcation that belong to the config

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: required("DATABASE_URL"),
            jwt_secret: required("JWT_SECRET"),
            port: env::var("PORT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(8080),

            admin_email: env::var("ADMIN_EMAIL")
                .unwrap_or_else(|_| "admin@crm.local".into()),

            admin_password: env::var("ADMIN_PASSWORD")
                .unwrap_or_else(|_| "admin123".into()),

            admin_name: env::var("ADMIN_NAME")
                .unwrap_or_else(|_| "Admin".into()),

            static_dir: env::var("STATIC_DIR")
                .ok()
                .filter(|d| !d.is_empty()),
        }
    }

}


fn required(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("Environment variable {} is required", name))
}