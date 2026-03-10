use sea_orm::{Database, DatabaseConnection, DbErr};

pub fn database_url_from_env() -> Result<String, std::env::VarError> {
    dotenvy::dotenv().ok();
    std::env::var("DATABASE_URL")
}

pub async fn connect_with_url(database_url: &str) -> Result<DatabaseConnection, DbErr> {
    Database::connect(database_url).await
}
