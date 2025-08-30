use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::{
    error::{AppError, Result},
    models::{
        User, UserPublic, RegisterRequest, LoginRequest, AuthResponse,
        auth::{create_jwt_token},
    },
    utils::{hash_password, verify_password, validate_password_strength},
};

pub struct AuthService {
    pool: PgPool,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(pool: PgPool, jwt_secret: String) -> Self {
        Self { pool, jwt_secret }
    }

    /// 사용자 회원가입
    pub async fn register(&self, request: RegisterRequest) -> Result<AuthResponse> {
        // 비밀번호 강도 검증
        validate_password_strength(&request.password)?;

        // 사용자명 중복 검사
        let existing_user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE username = $1 OR email = $2"
        )
        .bind(&request.username)
        .bind(&request.email)
        .fetch_optional(&self.pool)
        .await?;

        if existing_user.is_some() {
            return Err(AppError::UserAlreadyExists);
        }

        // 비밀번호 해싱
        let password_hash = hash_password(&request.password)?;

        // 사용자 생성
        let user_id = Uuid::new_v4();
        let now = Utc::now();

        let user = sqlx::query_as::<_, User>(
            r#"
            INSERT INTO users (id, username, email, password_hash, display_name, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#
        )
        .bind(user_id)
        .bind(&request.username)
        .bind(&request.email)
        .bind(password_hash)
        .bind(request.display_name)
        .bind(now)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        // JWT 토큰 생성
        let token = create_jwt_token(user.id, &user.username, &self.jwt_secret)?;
        
        let expires_at = Utc::now() + chrono::Duration::hours(24);

        Ok(AuthResponse {
            token,
            user: user.into(),
            expires_at,
        })
    }

    /// 사용자 로그인
    pub async fn login(&self, request: LoginRequest) -> Result<AuthResponse> {
        // 사용자 조회
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE username = $1"
        )
        .bind(&request.username)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::InvalidCredentials)?;

        // 비밀번호 검증
        let is_valid = verify_password(&request.password, &user.password_hash)?;
        if !is_valid {
            return Err(AppError::InvalidCredentials);
        }

        // 로그인 시 온라인 상태 업데이트
        sqlx::query(
            "UPDATE users SET is_online = true, last_seen = NOW() WHERE id = $1"
        )
        .bind(user.id)
        .execute(&self.pool)
        .await?;

        // JWT 토큰 생성
        let token = create_jwt_token(user.id, &user.username, &self.jwt_secret)?;
        
        let expires_at = Utc::now() + chrono::Duration::hours(24);

        Ok(AuthResponse {
            token,
            user: user.into(),
            expires_at,
        })
    }

    /// 사용자 로그아웃 (온라인 상태 업데이트)
    pub async fn logout(&self, user_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE users SET is_online = false, last_seen = NOW() WHERE id = $1"
        )
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 토큰 갱신
    pub async fn refresh_token(&self, user_id: Uuid) -> Result<AuthResponse> {
        // 사용자 조회
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        // 새 토큰 생성
        let token = create_jwt_token(user.id, &user.username, &self.jwt_secret)?;
        
        let expires_at = Utc::now() + chrono::Duration::hours(24);

        Ok(AuthResponse {
            token,
            user: user.into(),
            expires_at,
        })
    }
}