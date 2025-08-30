use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

use super::UserPublic;

/// 메시지 데이터베이스 모델
#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct Message {
    pub id: Uuid,
    pub room_id: Uuid,
    pub user_id: Uuid,
    pub content: String,
    pub message_type: String,
    pub metadata: Option<JsonValue>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 메시지 타입 열거형
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageType {
    Text,
    Image,
    File,
    System,
}

impl From<String> for MessageType {
    fn from(msg_type: String) -> Self {
        match msg_type.as_str() {
            "image" => MessageType::Image,
            "file" => MessageType::File,
            "system" => MessageType::System,
            _ => MessageType::Text,
        }
    }
}

impl From<MessageType> for String {
    fn from(msg_type: MessageType) -> Self {
        match msg_type {
            MessageType::Text => "text".to_string(),
            MessageType::Image => "image".to_string(),
            MessageType::File => "file".to_string(),
            MessageType::System => "system".to_string(),
        }
    }
}

/// 메시지 생성 요청
#[derive(Debug, Deserialize)]
pub struct CreateMessageRequest {
    pub content: String,
    pub message_type: Option<String>,
    pub metadata: Option<JsonValue>,
}

/// 사용자 정보가 포함된 메시지 응답
#[derive(Debug, Serialize)]
pub struct MessageResponse {
    pub id: Uuid,
    pub room_id: Uuid,
    pub user: UserPublic,
    pub content: String,
    pub message_type: String,
    pub metadata: Option<JsonValue>,
    pub created_at: DateTime<Utc>,
}

/// WebSocket 메시지 타입들
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketMessage {
    #[serde(rename = "join_room")]
    JoinRoom {
        room_id: Uuid,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "leave_room")]
    LeaveRoom {
        room_id: Uuid,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "send_message")]
    SendMessage {
        room_id: Uuid,
        content: String,
        message_type: String,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "message_received")]
    MessageReceived {
        id: Uuid,
        room_id: Uuid,
        user: UserPublic,
        content: String,
        message_type: String,
        created_at: DateTime<Utc>,
    },
    #[serde(rename = "user_joined")]
    UserJoined {
        room_id: Uuid,
        user: UserPublic,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "user_left")]
    UserLeft {
        room_id: Uuid,
        user_id: Uuid,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "typing")]
    Typing {
        room_id: Uuid,
        user_id: Uuid,
        is_typing: bool,
        timestamp: DateTime<Utc>,
    },
    #[serde(rename = "error")]
    Error {
        message: String,
        timestamp: DateTime<Utc>,
    },
}

/// 메시지 페이지네이션 쿼리
#[derive(Debug, Deserialize)]
pub struct MessageQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub before: Option<DateTime<Utc>>,
}

impl Default for MessageQuery {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(50),
            before: None,
        }
    }
}