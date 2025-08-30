use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::{
    error::{AppError, Result},
    models::{
        Room, RoomDetails, CreateRoomRequest, UpdateRoomRequest, 
        RoomMember, MemberRole, UserPublic
    },
};

pub struct RoomService {
    pool: PgPool,
}

impl RoomService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// 새 채팅방 생성
    pub async fn create_room(&self, user_id: Uuid, request: CreateRoomRequest) -> Result<Room> {
        let room_id = Uuid::new_v4();
        let now = Utc::now();

        let room = sqlx::query_as::<_, Room>(
            r#"
            INSERT INTO rooms (id, name, description, is_private, owner_id, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING *
            "#
        )
        .bind(room_id)
        .bind(&request.name)
        .bind(&request.description)
        .bind(request.is_private.unwrap_or(false))
        .bind(user_id)
        .bind(now)
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        Ok(room)
    }

    /// 채팅방 조회
    pub async fn get_room_by_id(&self, room_id: Uuid) -> Result<Room> {
        let room = sqlx::query_as::<_, Room>(
            "SELECT * FROM rooms WHERE id = $1"
        )
        .bind(room_id)
        .fetch_optional(&self.pool)
        .await?
        .ok_or(AppError::NotFound)?;

        Ok(room)
    }

    /// 채팅방 상세 정보 조회 (멤버 수 포함)
    pub async fn get_room_details(&self, room_id: Uuid) -> Result<RoomDetails> {
        // 먼저 룸 정보 가져오기
        let room = self.get_room_by_id(room_id).await?;
        
        // 멤버 수 조회
        let member_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM room_members WHERE room_id = $1"
        )
        .bind(room_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(RoomDetails {
            id: room.id,
            name: room.name,
            description: room.description,
            is_private: room.is_private,
            owner_id: room.owner_id,
            member_count,
            created_at: room.created_at,
            updated_at: room.updated_at,
        })
    }

    /// 채팅방 업데이트 (방장만 가능)
    pub async fn update_room(
        &self, 
        room_id: Uuid, 
        user_id: Uuid, 
        request: UpdateRoomRequest
    ) -> Result<Room> {
        // 방장 권한 확인
        let room = self.get_room_by_id(room_id).await?;
        if room.owner_id != user_id {
            return Err(AppError::Forbidden);
        }

        let updated_room = sqlx::query_as::<_, Room>(
            r#"
            UPDATE rooms 
            SET name = COALESCE($1, name),
                description = COALESCE($2, description),
                is_private = COALESCE($3, is_private),
                updated_at = NOW()
            WHERE id = $4
            RETURNING *
            "#
        )
        .bind(request.name)
        .bind(request.description)
        .bind(request.is_private)
        .bind(room_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(updated_room)
    }

    /// 채팅방 삭제 (방장만 가능)
    pub async fn delete_room(&self, room_id: Uuid, user_id: Uuid) -> Result<()> {
        // 방장 권한 확인
        let room = self.get_room_by_id(room_id).await?;
        if room.owner_id != user_id {
            return Err(AppError::Forbidden);
        }

        let result = sqlx::query("DELETE FROM rooms WHERE id = $1")
            .bind(room_id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }

        Ok(())
    }

    /// 채팅방 참여
    pub async fn join_room(&self, room_id: Uuid, user_id: Uuid) -> Result<()> {
        // 채팅방 존재 확인
        self.get_room_by_id(room_id).await?;

        // 이미 멤버인지 확인
        let existing_member = sqlx::query_as::<_, RoomMember>(
            "SELECT * FROM room_members WHERE room_id = $1 AND user_id = $2"
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        if existing_member.is_some() {
            return Err(AppError::Validation("Already a member of this room".to_string()));
        }

        // 멤버로 추가
        sqlx::query(
            r#"
            INSERT INTO room_members (room_id, user_id, role, joined_at)
            VALUES ($1, $2, 'member', NOW())
            "#
        )
        .bind(room_id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    /// 채팅방 나가기
    pub async fn leave_room(&self, room_id: Uuid, user_id: Uuid) -> Result<()> {
        // 방장은 나갈 수 없음
        let room = self.get_room_by_id(room_id).await?;
        if room.owner_id == user_id {
            return Err(AppError::Validation("Owner cannot leave the room".to_string()));
        }

        let result = sqlx::query(
            "DELETE FROM room_members WHERE room_id = $1 AND user_id = $2"
        )
        .bind(room_id)
        .bind(user_id)
        .execute(&self.pool)
        .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }

        Ok(())
    }

    /// 채팅방 멤버 목록 조회
    pub async fn get_room_members(&self, room_id: Uuid) -> Result<Vec<UserPublic>> {
        let members = sqlx::query_as::<_, crate::models::User>(
            r#"
            SELECT u.* 
            FROM users u
            INNER JOIN room_members rm ON u.id = rm.user_id
            WHERE rm.room_id = $1
            ORDER BY rm.role DESC, u.username
            "#
        )
        .bind(room_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(members.into_iter().map(|u| u.into()).collect())
    }

    /// 사용자가 채팅방의 멤버인지 확인
    pub async fn is_member(&self, room_id: Uuid, user_id: Uuid) -> Result<bool> {
        let member = sqlx::query_as::<_, RoomMember>(
            "SELECT * FROM room_members WHERE room_id = $1 AND user_id = $2"
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(member.is_some())
    }

    /// 공개 채팅방 목록 조회
    pub async fn get_public_rooms(&self, limit: i64, offset: i64) -> Result<Vec<RoomDetails>> {
        let rooms = sqlx::query_as::<_, Room>(
            r#"
            SELECT * FROM rooms 
            WHERE is_private = false
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let mut room_details = Vec::new();
        for room in rooms {
            let member_count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM room_members WHERE room_id = $1"
            )
            .bind(room.id)
            .fetch_one(&self.pool)
            .await?;

            room_details.push(RoomDetails {
                id: room.id,
                name: room.name,
                description: room.description,
                is_private: room.is_private,
                owner_id: room.owner_id,
                member_count,
                created_at: room.created_at,
                updated_at: room.updated_at,
            });
        }

        Ok(room_details)
    }
}