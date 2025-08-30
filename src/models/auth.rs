use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use jsonwebtoken::{Header, EncodingKey, DecodingKey, Validation, Algorithm};

use super::UserPublic;
use crate::error::{AppError, Result};

/// JWT Claims 구조체
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,        // subject (user_id)
    pub username: String,   // 사용자명
    pub exp: usize,         // expiration time
    pub iat: usize,         // issued at
}

/// 로그인 요청
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// 회원가입 요청 (CreateUserRequest와 동일하지만 의미상 분리)
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

/// 인증 응답
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: UserPublic,
    pub expires_at: DateTime<Utc>,
}

/// 토큰 갱신 요청
#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub token: String,
}

/// JWT 토큰 생성 함수
pub fn create_jwt_token(user_id: Uuid, username: &str, secret: &str) -> Result<String> {
    let now = chrono::Utc::now();
    let exp = (now + chrono::Duration::hours(24)).timestamp() as usize;
    let iat = now.timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        exp,
        iat,
    };

    let token = jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_ref()),
    )?;

    Ok(token)
}

/// JWT 토큰 검증 함수
pub fn verify_jwt_token(token: &str, secret: &str) -> Result<Claims> {
    let token_data = jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    )?;

    Ok(token_data.claims)
}

/// 토큰에서 사용자 ID 추출
pub fn extract_user_id_from_token(token: &str, secret: &str) -> Result<Uuid> {
    let claims = verify_jwt_token(token, secret)?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Validation("Invalid user ID in token".to_string()))?;
    
    Ok(user_id)
}