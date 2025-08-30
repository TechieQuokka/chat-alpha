use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::{AppError, Result},
    models::{User, UserPublic, UpdateUserRequest, UpdateOnlineStatusRequest},
};

pub struct UserService {
    pool: PgPool,
}

impl UserService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// ID로 사용자 조회
    pub async fn get_user_by_id(&self, user_id: Uuid) -> Result<UserPublic> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        Ok(user.into())
    }

    /// 사용자명으로 사용자 조회
    pub async fn get_user_by_username(&self, username: &str) -> Result<UserPublic> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE username = $1"
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        Ok(user.into())
    }

    /// 온라인 사용자 목록 조회
    pub async fn get_online_users(&self) -> Result<Vec<UserPublic>> {
        let users = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE is_online = true ORDER BY username"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(users.into_iter().map(|u| u.into()).collect())
    }

    /// 사용자 정보 업데이트
    pub async fn update_user(
        &self, 
        user_id: Uuid, 
        request: UpdateUserRequest
    ) -> Result<UserPublic> {
        let user = sqlx::query_as::<_, User>(
            r#"
            UPDATE users 
            SET display_name = COALESCE($1, display_name),
                avatar_url = COALESCE($2, avatar_url),
                updated_at = NOW()
            WHERE id = $3
            RETURNING *
            "#
        )
        .bind(request.display_name)
        .bind(request.avatar_url)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        Ok(user.into())
    }

    /// 사용자 온라인 상태 업데이트
    pub async fn update_online_status(
        &self, 
        user_id: Uuid, 
        request: UpdateOnlineStatusRequest
    ) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE users 
            SET is_online = $1, 
                last_seen = CASE WHEN $1 = false THEN NOW() ELSE last_seen END,
                updated_at = NOW()
            WHERE id = $2
            "#
        )
        .bind(request.is_online)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 사용자의 채팅방 목록 조회
    pub async fn get_user_rooms(&self, user_id: Uuid) -> Result<Vec<crate::models::Room>> {
        let rooms = sqlx::query_as::<_, crate::models::Room>(
            r#"
            SELECT r.* 
            FROM rooms r
            INNER JOIN room_members rm ON r.id = rm.room_id
            WHERE rm.user_id = $1
            ORDER BY r.updated_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rooms)
    }

    /// 사용자 삭제
    pub async fn delete_user(&self, user_id: Uuid) -> Result<()> {
        let result = sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }

        Ok(())
    }
}