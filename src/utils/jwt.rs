use axum::{
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap},
};
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    models::auth::verify_jwt_token,
};

/// JWT 인증이 필요한 핸들러에서 사용하는 추출기
#[derive(Debug)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub username: String,
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self> {
        // Authorization 헤더에서 Bearer 토큰 추출
        let headers = &parts.headers;
        let auth_header = headers
            .get("authorization")
            .ok_or(AppError::Unauthorized)?
            .to_str()
            .map_err(|_| AppError::Unauthorized)?;

        if !auth_header.starts_with("Bearer ") {
            return Err(AppError::Unauthorized);
        }

        let token = &auth_header[7..]; // "Bearer " 제거

        // JWT 시크릿은 환경변수에서 가져옴
        let jwt_secret = std::env::var("JWT_SECRET")
            .unwrap_or_else(|_| "default-secret-key".to_string());

        // 토큰 검증
        let claims = verify_jwt_token(token, &jwt_secret)?;
        
        // 토큰 만료 확인
        let now = chrono::Utc::now().timestamp() as usize;
        if claims.exp < now {
            return Err(AppError::Unauthorized);
        }

        // 사용자 ID 파싱
        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AppError::Validation("Invalid user ID in token".to_string()))?;

        Ok(AuthenticatedUser {
            user_id,
            username: claims.username,
        })
    }
}