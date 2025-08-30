# Chat Alpha - Rust Chat Application Architecture

## Project Overview

**Purpose**: Simple web-based chat application built with Rust for learning purposes  
**Focus**: Understanding Rust ecosystem, async programming, and web development  
**Database**: PostgreSQL (chat_alpha_db)  
**Target**: Web clients only (no mobile)

## Architecture Design

### System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Web Client                               │
│                     (HTML/CSS/JS)                               │
└─────────────────────┬───────────────────────────────────────────┘
                      │ HTTP + WebSocket
                      │
┌─────────────────────▼───────────────────────────────────────────┐
│                   Rust Chat Server                             │
│                                                                 │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐             │
│  │    Axum     │  │  WebSocket  │  │ Static File │             │
│  │   Router    │  │   Handler   │  │   Server    │             │
│  │             │  │             │  │             │             │
│  └─────────────┘  └─────────────┘  └─────────────┘             │
│                                                                 │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                Business Logic Layer                         ││
│  │  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐      ││
│  │  │   Auth   │ │   User   │ │   Room   │ │ Message  │      ││
│  │  │ Service  │ │ Service  │ │ Service  │ │ Service  │      ││
│  │  └──────────┘ └──────────┘ └──────────┘ └──────────┘      ││
│  └─────────────────────────────────────────────────────────────┘│
│                                                                 │
│  ┌─────────────────────────────────────────────────────────────┐│
│  │                   Database Layer                            ││
│  │              (SQLx + Connection Pool)                       ││
│  └─────────────────────────────────────────────────────────────┘│
└─────────────────────────────────────────────────────────────────┘
                                 │
┌────────────────────────────────▼────────────────────────────────┐
│                     PostgreSQL                                  │
│                   chat_alpha_db                                 │
│                                                                 │
│  ┌────────┐ ┌────────┐ ┌─────────┐ ┌─────────────┐             │
│  │ users  │ │ rooms  │ │messages │ │room_members │             │
│  └────────┘ └────────┘ └─────────┘ └─────────────┘             │
└─────────────────────────────────────────────────────────────────┘
```

## Technology Stack

### Core Rust Dependencies
```toml
[dependencies]
# Async runtime - 비동기 프로그래밍 핵심
tokio = { version = "1.0", features = ["full"] }

# Web framework - HTTP 서버 및 라우팅
axum = { version = "0.7", features = ["ws"] }

# Database ORM - 컴파일 타임 SQL 검증
sqlx = { version = "0.7", features = [
    "runtime-tokio-rustls", 
    "postgres", 
    "uuid", 
    "chrono", 
    "json"
] }

# Serialization - JSON 직렬화/역직렬화
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# UUID generation - 고유 식별자
uuid = { version = "1.0", features = ["v4", "serde"] }

# Date/Time handling - 시간 처리
chrono = { version = "0.4", features = ["serde"] }

# Password hashing - 보안
bcrypt = "0.15"

# JWT tokens - 인증
jsonwebtoken = "9.0"

# WebSocket support - 실시간 통신
tokio-tungstenite = "0.21"

# Logging - 로깅
tracing = "0.1"
tracing-subscriber = "0.3"

# Error handling - 에러 처리
anyhow = "1.0"

# Environment variables - 환경 설정
dotenv = "0.15"
```

### Rust Learning Points

1. **Async/Await Programming**
   - Tokio runtime 이해
   - Future와 Stream 개념
   - 비동기 함수 작성법

2. **Memory Safety & Ownership**
   - Ownership, borrowing, lifetimes
   - Arc, Mutex를 통한 shared state
   - Clone vs Move semantics

3. **Error Handling**
   - Result<T, E> 타입 활용
   - ? operator 사용법
   - anyhow crate로 에러 체이닝

4. **Trait System**
   - Serde traits (Serialize, Deserialize)
   - Custom trait 구현
   - Generic programming

5. **Module System**
   - pub, mod 키워드
   - Crate 구조 설계
   - Use statements

## Database Schema

### Tables Structure

```sql
-- 사용자 테이블
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(50) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    display_name VARCHAR(100),
    avatar_url VARCHAR(500),
    is_online BOOLEAN DEFAULT false,
    last_seen TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 채팅방 테이블
CREATE TABLE rooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(100) NOT NULL,
    description TEXT,
    is_private BOOLEAN DEFAULT false,
    owner_id UUID REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 메시지 테이블
CREATE TABLE messages (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    room_id UUID REFERENCES rooms(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    content TEXT NOT NULL,
    message_type VARCHAR(20) DEFAULT 'text',
    metadata JSONB,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
);

-- 채팅방 멤버 테이블
CREATE TABLE room_members (
    room_id UUID REFERENCES rooms(id) ON DELETE CASCADE,
    user_id UUID REFERENCES users(id) ON DELETE CASCADE,
    role VARCHAR(20) DEFAULT 'member',
    joined_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

-- 인덱스 생성 (성능 최적화)
CREATE INDEX idx_messages_room_created ON messages(room_id, created_at);
CREATE INDEX idx_messages_user ON messages(user_id);
CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_room_members_user ON room_members(user_id);
```

## Project Structure

```
chat-alpha/
├── Cargo.toml              # 의존성 및 프로젝트 설정
├── .env                    # 환경 변수 (git에서 제외)
├── .gitignore
├── README.md
├── ARCHITECTURE.md         # 이 문서
│
├── migrations/             # 데이터베이스 스키마 변경
│   ├── 001_create_users.sql
│   ├── 002_create_rooms.sql
│   ├── 003_create_messages.sql
│   └── 004_create_room_members.sql
│
├── src/
│   ├── main.rs            # 프로그램 진입점
│   │
│   ├── config/            # 설정 관리
│   │   ├── mod.rs
│   │   └── database.rs    # DB 연결 설정
│   │
│   ├── models/            # 데이터 구조체
│   │   ├── mod.rs
│   │   ├── user.rs        # User 구조체
│   │   ├── room.rs        # Room 구조체
│   │   ├── message.rs     # Message 구조체
│   │   └── auth.rs        # 인증 관련 타입
│   │
│   ├── handlers/          # HTTP 핸들러 (컨트롤러)
│   │   ├── mod.rs
│   │   ├── auth.rs        # 로그인/회원가입
│   │   ├── users.rs       # 사용자 API
│   │   ├── rooms.rs       # 채팅방 API
│   │   ├── messages.rs    # 메시지 API
│   │   └── websocket.rs   # WebSocket 처리
│   │
│   ├── services/          # 비즈니스 로직
│   │   ├── mod.rs
│   │   ├── auth_service.rs    # 인증 서비스
│   │   ├── user_service.rs    # 사용자 서비스
│   │   ├── room_service.rs    # 채팅방 서비스
│   │   └── message_service.rs # 메시지 서비스
│   │
│   ├── utils/             # 유틸리티 함수
│   │   ├── mod.rs
│   │   ├── jwt.rs         # JWT 토큰 처리
│   │   └── password.rs    # 비밀번호 해싱
│   │
│   └── error.rs           # 에러 타입 정의
│
└── static/                # 정적 파일 (웹 클라이언트)
    ├── index.html         # 메인 페이지
    ├── style.css          # 스타일시트
    └── app.js             # 클라이언트 JavaScript
```

## API Design

### REST Endpoints

```rust
// 인증 관련
POST   /api/auth/register     // 회원가입
POST   /api/auth/login        // 로그인
POST   /api/auth/logout       // 로그아웃
POST   /api/auth/refresh      // 토큰 갱신

// 사용자 관련
GET    /api/users/me          // 내 프로필 조회
PUT    /api/users/me          // 내 프로필 수정
GET    /api/users/:id         // 사용자 조회
GET    /api/users/online      // 온라인 사용자 목록

// 채팅방 관련
GET    /api/rooms             // 내 채팅방 목록
POST   /api/rooms             // 채팅방 생성
GET    /api/rooms/:id         // 채팅방 상세 정보
PUT    /api/rooms/:id         // 채팅방 정보 수정
DELETE /api/rooms/:id         // 채팅방 삭제
POST   /api/rooms/:id/join    // 채팅방 참여
POST   /api/rooms/:id/leave   // 채팅방 나가기

// 메시지 관련
GET    /api/rooms/:id/messages  // 메시지 기록 조회 (페이징)
POST   /api/rooms/:id/messages  // 메시지 전송 (HTTP 대안)
```

### WebSocket Protocol

```javascript
// 연결 엔드포인트
WS /ws?token=<jwt_token>

// 메시지 타입 정의
{
  "type": "join_room",
  "room_id": "uuid",
  "timestamp": "2024-01-01T00:00:00Z"
}

{
  "type": "send_message",
  "room_id": "uuid",
  "content": "안녕하세요!",
  "message_type": "text",
  "timestamp": "2024-01-01T00:00:00Z"
}

{
  "type": "message_received",
  "id": "uuid",
  "room_id": "uuid",
  "user": {
    "id": "uuid",
    "username": "john_doe",
    "display_name": "John Doe"
  },
  "content": "안녕하세요!",
  "message_type": "text",
  "created_at": "2024-01-01T00:00:00Z"
}
```

## Core Components

### Application State
```rust
// 전역 애플리케이션 상태
pub struct AppState {
    pub db: PgPool,                    // 데이터베이스 연결 풀
    pub jwt_secret: String,            // JWT 시크릿 키
    pub connections: ConnectionManager, // WebSocket 연결 관리
}

// WebSocket 연결 관리자
pub struct ConnectionManager {
    connections: HashMap<Uuid, WebSocketSender>,
    room_members: HashMap<Uuid, HashSet<Uuid>>,
}
```

### Key Rust Concepts in Use

1. **Ownership & Borrowing**
   ```rust
   // 데이터 이동 vs 참조
   async fn handle_message(state: &AppState, message: Message) -> Result<()>
   ```

2. **Error Handling**
   ```rust
   // Result 타입 활용
   type Result<T> = std::result::Result<T, AppError>;
   
   // ? 연산자로 에러 전파
   let user = get_user_by_id(user_id).await?;
   ```

3. **Async Programming**
   ```rust
   // 비동기 함수 정의
   async fn send_message_to_room(room_id: Uuid, message: Message) -> Result<()>
   ```

4. **Pattern Matching**
   ```rust
   // enum 타입과 match 표현식
   match message_type {
       MessageType::JoinRoom { room_id } => handle_join(room_id).await,
       MessageType::SendMessage { content } => handle_send(content).await,
       _ => Ok(())
   }
   ```

## Environment Setup

### Database Configuration
```bash
# .env 파일
DATABASE_URL=postgresql://postgres:2147483647@localhost/chat_alpha_db
JWT_SECRET=your-super-secure-jwt-secret-key-here
HOST=127.0.0.1
PORT=8080
```

### Development Commands
```bash
# 데이터베이스 생성
createdb -h localhost -U postgres chat_alpha_db

# 마이그레이션 실행
sqlx migrate run

# 개발 서버 실행
cargo run

# 테스트 실행
cargo test

# 릴리스 빌드
cargo build --release
```

## Security Considerations

1. **Password Security**: bcrypt 해싱
2. **Authentication**: JWT 토큰 기반 인증
3. **Input Validation**: 사용자 입력 검증
4. **SQL Injection**: SQLx의 컴파일 타임 검증
5. **CORS**: 적절한 CORS 설정

## Performance Features

1. **Connection Pooling**: PostgreSQL 연결 풀링
2. **Async I/O**: 논블로킹 I/O 처리
3. **Memory Efficiency**: Rust의 제로코스트 추상화
4. **Database Indexing**: 적절한 인덱스 설계

## Next Steps

1. **프로젝트 초기화**: `cargo new chat-alpha` 실행
2. **의존성 추가**: Cargo.toml 설정
3. **데이터베이스 설정**: PostgreSQL 설치 및 설정
4. **기본 구조 구현**: main.rs부터 시작
5. **점진적 기능 추가**: 인증 → 채팅방 → 메시지 → WebSocket

이 아키텍처는 Rust 언어의 핵심 개념들(소유권, 에러 처리, 비동기 프로그래밍, 트레이트 시스템)을 실제 프로젝트를 통해 학습할 수 있도록 설계되었습니다.