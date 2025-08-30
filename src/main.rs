use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    extract::{Query, State, Path},
    http::{StatusCode, Uri},
    response::{Html, IntoResponse, Json, Response},
    routing::{get, post, put, delete},
    Router,
};
use dotenv::dotenv;
use serde_json::{json, Value};
use sqlx::PgPool;
use std::{collections::HashMap, env, net::SocketAddr, sync::Arc};
use tokio::sync::{broadcast, RwLock};
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    services::ServeDir,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;
use std::sync::Mutex;
use futures::{SinkExt, StreamExt};

mod config;
mod error;
mod models;
mod services;
mod utils;

use crate::{
    config::{DatabaseConfig, create_pool, run_migrations},
    error::{AppError, Result},
    models::*,
    services::*,
    utils::AuthenticatedUser,
};

/// 애플리케이션 전역 상태
#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub auth_service: Arc<AuthService>,
    pub user_service: Arc<UserService>,
    pub room_service: Arc<RoomService>,
    pub message_service: Arc<MessageService>,
    pub websocket_broadcast: broadcast::Sender<String>,
    pub connections: Arc<Mutex<HashMap<Uuid, broadcast::Sender<String>>>>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 환경 변수 로드
    dotenv().ok();

    // 로깅 초기화
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "chat_alpha=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // 데이터베이스 설정 및 연결
    let db_config = DatabaseConfig::from_env()?;
    let pool = create_pool(&db_config).await?;
    
    // 마이그레이션 실행
    run_migrations(&pool).await?;

    // JWT 시크릿 키
    let jwt_secret = env::var("JWT_SECRET")
        .unwrap_or_else(|_| "default-secret-key".to_string());

    // 서비스 초기화
    let auth_service = Arc::new(AuthService::new(pool.clone(), jwt_secret));
    let user_service = Arc::new(UserService::new(pool.clone()));
    let room_service = Arc::new(RoomService::new(pool.clone()));
    let message_service = Arc::new(MessageService::new(pool.clone()));

    // WebSocket 브로드캐스트 채널
    let (broadcast_tx, _) = broadcast::channel(100);
    let connections = Arc::new(Mutex::new(HashMap::new()));

    // 애플리케이션 상태
    let app_state = AppState {
        db: pool,
        auth_service,
        user_service,
        room_service,
        message_service,
        websocket_broadcast: broadcast_tx,
        connections,
    };

    // 라우터 설정
    let app = create_router(app_state);

    // 서버 시작
    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8888".to_string());
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;

    tracing::info!("🚀 Chat Alpha server starting on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn create_router(state: AppState) -> Router {
    Router::new()
        // 정적 파일 서빙
        .route("/", get(serve_index))
        .nest_service("/static", ServeDir::new("static"))
        
        // API 라우트
        .route("/api/auth/register", post(auth_register))
        .route("/api/auth/login", post(auth_login))
        .route("/api/auth/logout", post(auth_logout))
        .route("/api/auth/refresh", post(auth_refresh))
        
        .route("/api/users/me", get(get_current_user))
        .route("/api/users/me", put(update_current_user))
        .route("/api/users/online", get(get_online_users))
        .route("/api/users/:id", get(get_user_by_id))
        
        .route("/api/rooms", get(get_user_rooms))
        .route("/api/rooms", post(create_room))
        .route("/api/rooms/public", get(get_public_rooms))
        .route("/api/rooms/:id", get(get_room_details))
        .route("/api/rooms/:id", put(update_room))
        .route("/api/rooms/:id", delete(delete_room))
        .route("/api/rooms/:id/join", post(join_room))
        .route("/api/rooms/:id/leave", post(leave_room))
        .route("/api/rooms/:id/members", get(get_room_members))
        
        .route("/api/rooms/:id/messages", get(get_room_messages))
        .route("/api/rooms/:id/messages", post(send_message))
        
        // WebSocket 엔드포인트
        .route("/ws", get(websocket_handler))
        
        .layer(CorsLayer::permissive())
        .with_state(state)
}

// === 핸들러 구현 ===

async fn serve_index() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html>
<head>
    <title>Chat Alpha</title>
    <style>
        body { font-family: Arial, sans-serif; margin: 0; padding: 20px; }
        .container { max-width: 1200px; margin: 0 auto; }
        .auth-section { margin-bottom: 20px; padding: 20px; border: 1px solid #ddd; }
        .chat-section { display: none; }
        .messages { height: 400px; overflow-y: auto; border: 1px solid #ddd; padding: 10px; margin-bottom: 10px; }
        .message { margin-bottom: 10px; }
        .message-user { font-weight: bold; color: #007bff; }
        .message-time { font-size: 12px; color: #666; }
        input, button { padding: 8px; margin: 5px; }
        button { background: #007bff; color: white; border: none; cursor: pointer; }
        button:hover { background: #0056b3; }
    </style>
</head>
<body>
    <div class="container">
        <h1>🚀 Chat Alpha - Rust Chat App</h1>
        
        <div id="auth-section" class="auth-section">
            <h2>Login / Register</h2>
            <div>
                <input type="text" id="username" placeholder="Username">
                <input type="email" id="email" placeholder="Email">
                <input type="password" id="password" placeholder="Password">
                <button onclick="register()">Register</button>
                <button onclick="login()">Login</button>
            </div>
        </div>

        <div id="chat-section" class="chat-section">
            <h2>Chat Rooms</h2>
            <div id="rooms"></div>
            
            <h3>Messages</h3>
            <div id="messages" class="messages"></div>
            
            <div>
                <input type="text" id="message-input" placeholder="Type your message...">
                <button onclick="sendMessage()">Send</button>
            </div>
        </div>
    </div>

    <script>
        let token = localStorage.getItem('token');
        let currentRoom = null;
        let ws = null;

        if (token) {
            showChatSection();
        }

        async function register() {
            const username = document.getElementById('username').value;
            const email = document.getElementById('email').value;
            const password = document.getElementById('password').value;

            try {
                const response = await fetch('/api/auth/register', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ username, email, password })
                });

                const result = await response.json();
                if (result.success) {
                    token = result.data.token;
                    localStorage.setItem('token', token);
                    showChatSection();
                } else {
                    alert('Registration failed');
                }
            } catch (error) {
                alert('Error: ' + error.message);
            }
        }

        async function login() {
            const username = document.getElementById('username').value;
            const password = document.getElementById('password').value;

            try {
                const response = await fetch('/api/auth/login', {
                    method: 'POST',
                    headers: { 'Content-Type': 'application/json' },
                    body: JSON.stringify({ username, password })
                });

                const result = await response.json();
                if (result.success) {
                    token = result.data.token;
                    localStorage.setItem('token', token);
                    showChatSection();
                } else {
                    alert('Login failed');
                }
            } catch (error) {
                alert('Error: ' + error.message);
            }
        }

        function showChatSection() {
            document.getElementById('auth-section').style.display = 'none';
            document.getElementById('chat-section').style.display = 'block';
            loadRooms();
            connectWebSocket();
        }

        async function loadRooms() {
            try {
                const response = await fetch('/api/rooms/public', {
                    headers: { 'Authorization': `Bearer ${token}` }
                });

                const result = await response.json();
                if (result.success) {
                    const roomsDiv = document.getElementById('rooms');
                    roomsDiv.innerHTML = result.data.map(room => 
                        `<button onclick="joinRoom('${room.id}')">${room.name} (${room.member_count} members)</button>`
                    ).join(' ');
                }
            } catch (error) {
                console.error('Error loading rooms:', error);
            }
        }

        async function joinRoom(roomId) {
            try {
                await fetch(`/api/rooms/${roomId}/join`, {
                    method: 'POST',
                    headers: { 'Authorization': `Bearer ${token}` }
                });

                currentRoom = roomId;
                loadMessages(roomId);
            } catch (error) {
                console.error('Error joining room:', error);
            }
        }

        async function loadMessages(roomId) {
            try {
                const response = await fetch(`/api/rooms/${roomId}/messages`, {
                    headers: { 'Authorization': `Bearer ${token}` }
                });

                const result = await response.json();
                if (result.success) {
                    const messagesDiv = document.getElementById('messages');
                    messagesDiv.innerHTML = result.data.map(msg => 
                        `<div class="message">
                            <span class="message-user">${msg.user.username}:</span> 
                            ${msg.content}
                            <div class="message-time">${new Date(msg.created_at).toLocaleString()}</div>
                        </div>`
                    ).join('');
                    messagesDiv.scrollTop = messagesDiv.scrollHeight;
                }
            } catch (error) {
                console.error('Error loading messages:', error);
            }
        }

        async function sendMessage() {
            if (!currentRoom) {
                alert('Please join a room first');
                return;
            }

            const input = document.getElementById('message-input');
            const content = input.value.trim();
            if (!content) return;

            try {
                await fetch(`/api/rooms/${currentRoom}/messages`, {
                    method: 'POST',
                    headers: { 
                        'Authorization': `Bearer ${token}`,
                        'Content-Type': 'application/json'
                    },
                    body: JSON.stringify({ content })
                });

                input.value = '';
            } catch (error) {
                console.error('Error sending message:', error);
            }
        }

        function connectWebSocket() {
            const wsUrl = `ws://127.0.0.1:8888/ws`;
            ws = new WebSocket(wsUrl);

            ws.onmessage = function(event) {
                const message = JSON.parse(event.data);
                if (message.type === 'message_received' && message.room_id === currentRoom) {
                    const messagesDiv = document.getElementById('messages');
                    const messageHtml = `
                        <div class="message">
                            <span class="message-user">${message.user.username}:</span> 
                            ${message.content}
                            <div class="message-time">${new Date(message.created_at).toLocaleString()}</div>
                        </div>`;
                    messagesDiv.innerHTML += messageHtml;
                    messagesDiv.scrollTop = messagesDiv.scrollHeight;
                }
            };
        }

        // Enter key support
        document.getElementById('message-input').addEventListener('keypress', function(e) {
            if (e.key === 'Enter') {
                sendMessage();
            }
        });
    </script>
</body>
</html>
    "#)
}

// 인증 관련 핸들러들
async fn auth_register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.register(request).await?;
    Ok(Json(json!({ "success": true, "data": auth_response })))
}

async fn auth_login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.login(request).await?;
    Ok(Json(json!({ "success": true, "data": auth_response })))
}

async fn auth_logout(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    state.auth_service.logout(user.user_id).await?;
    Ok(Json(json!({ "success": true, "message": "Logged out successfully" })))
}

async fn auth_refresh(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let auth_response = state.auth_service.refresh_token(user.user_id).await?;
    Ok(Json(json!({ "success": true, "data": auth_response })))
}

// 사용자 관련 핸들러들
async fn get_current_user(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let user_data = state.user_service.get_user_by_id(user.user_id).await?;
    Ok(Json(json!({ "success": true, "data": user_data })))
}

async fn update_current_user(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Json(request): Json<UpdateUserRequest>,
) -> Result<Json<Value>> {
    let updated_user = state.user_service.update_user(user.user_id, request).await?;
    Ok(Json(json!({ "success": true, "data": updated_user })))
}

async fn get_online_users(
    State(state): State<AppState>,
    _user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let users = state.user_service.get_online_users().await?;
    Ok(Json(json!({ "success": true, "data": users })))
}

async fn get_user_by_id(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    _user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let user_data = state.user_service.get_user_by_id(id).await?;
    Ok(Json(json!({ "success": true, "data": user_data })))
}

// 채팅방 관련 핸들러들
async fn get_user_rooms(
    State(state): State<AppState>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let rooms = state.user_service.get_user_rooms(user.user_id).await?;
    Ok(Json(json!({ "success": true, "data": rooms })))
}

async fn create_room(
    State(state): State<AppState>,
    user: AuthenticatedUser,
    Json(request): Json<CreateRoomRequest>,
) -> Result<Json<Value>> {
    let room = state.room_service.create_room(user.user_id, request).await?;
    Ok(Json(json!({ "success": true, "data": room })))
}

async fn get_public_rooms(
    State(state): State<AppState>,
    Query(params): Query<HashMap<String, String>>,
    _user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let limit = params.get("limit").and_then(|s| s.parse().ok()).unwrap_or(20);
    let offset = params.get("offset").and_then(|s| s.parse().ok()).unwrap_or(0);
    
    let rooms = state.room_service.get_public_rooms(limit, offset).await?;
    Ok(Json(json!({ "success": true, "data": rooms })))
}

async fn get_room_details(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    _user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let room = state.room_service.get_room_details(room_id).await?;
    Ok(Json(json!({ "success": true, "data": room })))
}

async fn update_room(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    user: AuthenticatedUser,
    Json(request): Json<UpdateRoomRequest>,
) -> Result<Json<Value>> {
    let room = state.room_service.update_room(room_id, user.user_id, request).await?;
    Ok(Json(json!({ "success": true, "data": room })))
}

async fn delete_room(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    state.room_service.delete_room(room_id, user.user_id).await?;
    Ok(Json(json!({ "success": true, "message": "Room deleted successfully" })))
}

async fn join_room(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    state.room_service.join_room(room_id, user.user_id).await?;
    Ok(Json(json!({ "success": true, "message": "Joined room successfully" })))
}

async fn leave_room(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    state.room_service.leave_room(room_id, user.user_id).await?;
    Ok(Json(json!({ "success": true, "message": "Left room successfully" })))
}

async fn get_room_members(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    _user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let members = state.room_service.get_room_members(room_id).await?;
    Ok(Json(json!({ "success": true, "data": members })))
}

// 메시지 관련 핸들러들
async fn get_room_messages(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    Query(query): Query<MessageQuery>,
    user: AuthenticatedUser,
) -> Result<Json<Value>> {
    let messages = state.message_service.get_room_messages(room_id, user.user_id, query).await?;
    Ok(Json(json!({ "success": true, "data": messages })))
}

async fn send_message(
    State(state): State<AppState>,
    Path(room_id): Path<Uuid>,
    user: AuthenticatedUser,
    Json(request): Json<CreateMessageRequest>,
) -> Result<Json<Value>> {
    let message = state.message_service.create_message(room_id, user.user_id, request).await?;
    
    // WebSocket으로 브로드캐스트
    let ws_message = WebSocketMessage::MessageReceived {
        id: message.id,
        room_id: message.room_id,
        user: message.user.clone(),
        content: message.content.clone(),
        message_type: message.message_type.clone(),
        created_at: message.created_at,
    };
    
    if let Ok(ws_json) = serde_json::to_string(&ws_message) {
        let _ = state.websocket_broadcast.send(ws_json);
    }
    
    Ok(Json(json!({ "success": true, "data": message })))
}

// WebSocket 핸들러
async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> Response {
    ws.on_upgrade(move |socket| websocket_connection(socket, state))
}

async fn websocket_connection(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.websocket_broadcast.subscribe();
    
    // 브로드캐스트 메시지 수신 및 전송
    let send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    // 클라이언트 메시지 수신 처리
    let recv_task = tokio::spawn(async move {
        while let Some(msg) = receiver.next().await {
            if let Ok(msg) = msg {
                if let Message::Text(text) = msg {
                    tracing::debug!("Received WebSocket message: {}", text);
                }
            } else {
                break;
            }
        }
    });

    // 하나의 태스크가 완료되면 연결 종료
    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}
