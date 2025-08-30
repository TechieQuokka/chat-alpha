use sqlx::{PgPool, postgres::PgPoolOptions};
use std::env;
use anyhow::Result;

/// 데이터베이스 설정 구조체
#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
}

impl DatabaseConfig {
    /// 환경 변수에서 데이터베이스 설정을 로드
    pub fn from_env() -> Result<Self> {
        let url = env::var("DATABASE_URL")
            .map_err(|_| anyhow::anyhow!("DATABASE_URL must be set"))?;
        
        Ok(Self {
            url,
            max_connections: 10,
            min_connections: 1,
        })
    }
}

/// 데이터베이스 연결 풀 생성
pub async fn create_pool(config: &DatabaseConfig) -> Result<PgPool> {
    tracing::info!("Connecting to database: {}", config.url);
    
    // 먼저 데이터베이스 생성을 시도
    if let Err(_) = try_connect_to_database(&config.url).await {
        tracing::info!("Database does not exist, attempting to create it...");
        create_database_if_not_exists(config).await?;
    }
    
    let pool = PgPoolOptions::new()
        .max_connections(config.max_connections)
        .min_connections(config.min_connections)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&config.url)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create database pool: {}", e);
            e
        })?;
    
    // 연결 테스트
    sqlx::query("SELECT 1")
        .execute(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Database connection test failed: {}", e);
            e
        })?;
    
    tracing::info!(
        "Database connected successfully with {} max connections", 
        config.max_connections
    );
    
    Ok(pool)
}

/// 데이터베이스 연결 테스트
async fn try_connect_to_database(url: &str) -> Result<()> {
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(url)
        .await?;
    
    sqlx::query("SELECT 1").execute(&pool).await?;
    Ok(())
}

/// 데이터베이스가 존재하지 않으면 생성
async fn create_database_if_not_exists(config: &DatabaseConfig) -> Result<()> {
    // postgres 데이터베이스에 연결해서 chat_alpha_db 생성
    let postgres_url = config.url.replace("/chat_alpha_db", "/postgres");
    tracing::info!("Connecting to postgres database to create chat_alpha_db");
    
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(&postgres_url)
        .await
        .map_err(|e| {
            tracing::error!("Failed to connect to postgres database: {}", e);
            e
        })?;
    
    // 데이터베이스 생성
    sqlx::query("CREATE DATABASE chat_alpha_db")
        .execute(&pool)
        .await
        .map_err(|e| {
            tracing::error!("Failed to create database: {}", e);
            e
        })?;
    
    tracing::info!("Database chat_alpha_db created successfully");
    Ok(())
}

/// 데이터베이스 마이그레이션 실행
pub async fn run_migrations(pool: &PgPool) -> Result<()> {
    tracing::info!("Running database migrations...");
    sqlx::migrate!("./migrations").run(pool).await?;
    tracing::info!("Migrations completed successfully");
    Ok(())
}