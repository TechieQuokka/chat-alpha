use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{post},
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::{
    error::{AppError, Result},
    models::{RegisterRequest, LoginRequest, RefreshTokenRequest},
    services::AuthService,
    utils::AuthenticatedUser,
};

/// 애플리케이션 상태
#[derive(Clone)]
pub struct AppState {
    pub auth_service: Arc<AuthService>,
}

/// 회원가입 핸들러
pub async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.register(request).await?;
    
    Ok(Json(json!({
        "success": true,
        "data": auth_response
    })))
}

/// 로그인 핸들러
pub async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.login(request).await?;
    
    Ok(Json(json!({
        "success": true,
        "data": auth_response
    })))
}

/// 로그아웃 핸들러
pub async fn logout(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    state.auth_service.logout(user.user_id).await?;
    
    Ok(Json(json!({
        "success": true,
        "message": "Logged out successfully"
    })))
}

/// 토큰 갱신 핸들러
pub async fn refresh_token(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.refresh_token(user.user_id).await?;
    
    Ok(Json(json!({
        "success": true,
        "data": auth_response
    })))
}

/// 인증 라우터 생성
pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/logout", post(logout))
        .route("/refresh", post(refresh_token))
}