use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::{
    error::{AppError, Result},
    models::{
        Message, MessageResponse, CreateMessageRequest, MessageQuery, 
        UserPublic, User
    },
};

pub struct MessageService {
    pool: PgPool,
}

impl MessageService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// 새 메시지 생성
    pub async fn create_message(
        &self, 
        room_id: Uuid, 
        user_id: Uuid, 
        request: CreateMessageRequest
    ) -> Result<MessageResponse> {
        let message_id = Uuid::new_v4();
        let now = Utc::now();

        // 사용자가 해당 채팅방의 멤버인지 확인
        let member_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM room_members WHERE room_id = $1 AND user_id = $2"
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        if member_count == 0 {
            return Err(AppError::Forbidden);
        }

        // 메시지 생성
        let message = sqlx::query_as::<_, Message>(
            r#"
            INSERT INTO messages (id, room_id, user_id, content, message_type, metadata, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            RETURNING *
            "#
        )
        .bind(message_id)
        .bind(room_id)
        .bind(user_id)
        .bind(&request.content)
        .bind(request.message_type.unwrap_or_else(|| "text".to_string()))
        .bind(&request.metadata)
        .bind(now)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        // 사용자 정보 조회
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(MessageResponse {
            id: message.id,
            room_id: message.room_id,
            user: user.into(),
            content: message.content,
            message_type: message.message_type,
            metadata: message.metadata,
            created_at: message.created_at,
        })
    }

    /// 채팅방의 메시지 목록 조회 (페이지네이션)
    pub async fn get_room_messages(
        &self, 
        room_id: Uuid, 
        user_id: Uuid, 
        query: MessageQuery
    ) -> Result<Vec<MessageResponse>> {
        // 사용자가 해당 채팅방의 멤버인지 확인
        let member_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM room_members WHERE room_id = $1 AND user_id = $2"
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_one(&self.pool)
        .await?;

        if member_count == 0 {
            return Err(AppError::Forbidden);
        }

        let page = query.page.unwrap_or(1);
        let per_page = query.per_page.unwrap_or(50).min(100); // 최대 100개
        let offset = (page - 1) * per_page;

        // 메시지 조회
        let messages = if let Some(before) = query.before {
            sqlx::query_as::<_, Message>(
                r#"
                SELECT * FROM messages 
                WHERE room_id = $1 AND created_at < $2
                ORDER BY created_at DESC
                LIMIT $3 OFFSET $4
                "#
            )
            .bind(room_id)
            .bind(before)
            .bind(per_page)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, Message>(
                r#"
                SELECT * FROM messages 
                WHERE room_id = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#
            )
            .bind(room_id)
            .bind(per_page)
            .bind(offset)
            .fetch_all(&self.pool)
            .await?
        };

        let mut result = Vec::new();
        for message in messages {
            // 각 메시지의 사용자 정보 조회
            let user = sqlx::query_as::<_, User>(
                "SELECT * FROM users WHERE id = $1"
            )
            .bind(message.user_id)
            .fetch_one(&self.pool)
            .await?;

            result.push(MessageResponse {
                id: message.id,
                room_id: message.room_id,
                user: user.into(),
                content: message.content,
                message_type: message.message_type,
                metadata: message.metadata,
                created_at: message.created_at,
            });
        }

        // 시간순으로 정렬 (오래된 것부터)
        result.reverse();
        Ok(result)
    }

    /// 메시지 ID로 조회
    pub async fn get_message_by_id(&self, message_id: Uuid) -> Result<MessageResponse> {
        let message = sqlx::query_as::<_, Message>(
            "SELECT * FROM messages WHERE id = $1"
        )
        .bind(message_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(message.user_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(MessageResponse {
            id: message.id,
            room_id: message.room_id,
            user: user.into(),
            content: message.content,
            message_type: message.message_type,
            metadata: message.metadata,
            created_at: message.created_at,
        })
    }

    /// 메시지 삭제 (작성자만 가능)
    pub async fn delete_message(&self, message_id: Uuid, user_id: Uuid) -> Result<()> {
        let result = sqlx::query(
            "DELETE FROM messages WHERE id = $1 AND user_id = $2"
        )
        .bind(message_id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }

        Ok(())
    }

    /// 채팅방의 메시지 개수 조회
    pub async fn get_message_count(&self, room_id: Uuid) -> Result<i64> {
        let count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM messages WHERE room_id = $1"
        )
        .bind(room_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(count)
    }
}