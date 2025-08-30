# 🚀 Chat Alpha - Rust Real-time Chat Application

A modern, high-performance real-time chat application built with Rust, featuring WebSocket communication, JWT authentication, and PostgreSQL database integration.

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![PostgreSQL](https://img.shields.io/badge/postgres-%23316192.svg?style=for-the-badge&logo=postgresql&logoColor=white)
![WebSocket](https://img.shields.io/badge/websocket-010101?style=for-the-badge&logo=socket.io&logoColor=white)

## ✨ Features

### 🔐 Authentication & Security
- **JWT-based Authentication** - Secure token-based user authentication
- **Password Hashing** - Bcrypt password encryption for user security
- **Session Management** - Persistent login sessions with token validation

### 💬 Real-time Communication
- **WebSocket Integration** - Real-time bidirectional communication
- **Instant Messaging** - Sub-100ms message delivery
- **Broadcast Channels** - Efficient message distribution to room members
- **Unicode Support** - Full support for international characters and emojis

### 🏠 Room Management
- **Public/Private Rooms** - Flexible room visibility settings
- **Room Creation** - Users can create and manage chat rooms
- **Member Management** - Join/leave room functionality
- **Room Statistics** - Real-time member count display

### 🗄️ Database & Storage
- **PostgreSQL Integration** - Robust relational database
- **SQLx with Compile-time Verification** - Type-safe database queries
- **Automatic Migrations** - Database schema versioning and updates
- **Connection Pooling** - Efficient database connection management

### 🌐 Modern Web Interface
- **Embedded SPA Client** - Single-page application embedded in binary
- **Responsive Design** - Mobile-friendly user interface
- **Real-time Updates** - Live message feeds and room updates
- **Clean UI** - Minimalist, user-focused design

## 🛠️ Tech Stack

### Backend
- **[Rust](https://www.rust-lang.org/)** - Systems programming language for performance and safety
- **[Axum](https://github.com/tokio-rs/axum)** - Modern async web framework
- **[Tokio](https://tokio.rs/)** - Asynchronous runtime for Rust
- **[SQLx](https://github.com/launchbadge/sqlx)** - Async SQL toolkit with compile-time verification
- **[PostgreSQL](https://www.postgresql.org/)** - Advanced open source database

### Authentication & Security
- **[jsonwebtoken](https://github.com/Keats/jsonwebtoken)** - JWT implementation for Rust
- **[bcrypt](https://github.com/Keats/rust-bcrypt)** - Password hashing library

### Real-time Communication
- **[tokio-tungstenite](https://github.com/snapview/tokio-tungstenite)** - WebSocket implementation
- **[futures](https://github.com/rust-lang/futures-rs)** - Async utilities and abstractions

### Frontend
- **Vanilla JavaScript** - Lightweight client-side scripting
- **HTML5/CSS3** - Modern web standards
- **WebSocket API** - Real-time browser communication

## 🚀 Quick Start

### Prerequisites

- **Rust** (1.70+) - [Install Rust](https://rustup.rs/)
- **PostgreSQL** (12+) - [Install PostgreSQL](https://www.postgresql.org/download/)
- **Git** - [Install Git](https://git-scm.com/downloads)

### 1. Clone the Repository

```bash
git clone https://github.com/TechieQuokka/chat-alpha.git
cd chat-alpha
```

### 2. Environment Setup

Create a `.env` file in the project root:

```env
# Database Configuration
DATABASE_URL=postgresql://postgres:your_password@localhost:5432/chat_alpha_db
DB_HOST=localhost
DB_PORT=5432
DB_NAME=chat_alpha_db
DB_USER=postgres
DB_PASSWORD=your_password

# JWT Configuration
JWT_SECRET=your-super-secure-jwt-secret-key-here-change-in-production

# Server Configuration
HOST=127.0.0.1
PORT=8888

# Environment
RUST_LOG=debug
```

### 3. Database Setup

The application will automatically:
- Create the database if it doesn't exist
- Run all necessary migrations
- Set up the required tables and indexes

### 4. Run the Application

```bash
# Install dependencies and run
cargo run
```

### 5. Access the Application

Open your browser and navigate to:
```
http://127.0.0.1:8888
```

## 📖 Usage Guide

### Getting Started
1. **Register** - Create a new account with username, email, and password
2. **Login** - Sign in with your credentials
3. **Create Room** - Start a new chat room or join existing ones
4. **Chat** - Send messages and enjoy real-time communication!

### API Endpoints

#### Authentication
- `POST /api/auth/register` - User registration
- `POST /api/auth/login` - User login
- `POST /api/auth/logout` - User logout
- `POST /api/auth/refresh` - Token refresh

#### User Management
- `GET /api/users/me` - Get current user profile
- `PUT /api/users/me` - Update user profile
- `GET /api/users/online` - Get online users

#### Room Management
- `GET /api/rooms` - Get user's rooms
- `POST /api/rooms` - Create new room
- `GET /api/rooms/public` - Get public rooms
- `POST /api/rooms/:id/join` - Join a room
- `POST /api/rooms/:id/leave` - Leave a room

#### Messaging
- `GET /api/rooms/:id/messages` - Get room messages
- `POST /api/rooms/:id/messages` - Send message

#### WebSocket
- `GET /ws` - WebSocket connection endpoint

## 🏗️ Architecture

The application follows a clean 3-layer architecture:

```
┌─────────────────┐
│   Web Layer     │  ← HTTP handlers, WebSocket, Authentication
├─────────────────┤
│ Business Layer  │  ← Services, Business logic, Validation
├─────────────────┤
│   Data Layer    │  ← Models, Database access, Migrations
└─────────────────┘
```

### Key Components

- **`src/main.rs`** - Application entry point and routing
- **`src/handlers/`** - HTTP request handlers
- **`src/services/`** - Business logic layer
- **`src/models/`** - Data models and database schemas
- **`src/utils/`** - Utility functions (JWT, password hashing)
- **`migrations/`** - Database migration files

## 🔧 Development

### Running in Development Mode

```bash
# Run with hot reload (install cargo-watch first)
cargo install cargo-watch
cargo watch -x run

# Run tests
cargo test

# Check code formatting
cargo fmt --check

# Run linter
cargo clippy
```

### Database Management

```bash
# Create new migration
sqlx migrate add migration_name

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

## 📊 Performance Features

- **Memory Safety** - Rust's ownership system prevents memory leaks
- **Zero-cost Abstractions** - High-level features with no runtime overhead  
- **Async/Await** - Non-blocking I/O for high concurrency
- **Connection Pooling** - Efficient database connection management
- **Compile-time SQL Verification** - Catch SQL errors at compile time

## 🔒 Security Features

- **JWT Authentication** - Stateless authentication with secure tokens
- **Password Hashing** - Bcrypt with salt for secure password storage
- **SQL Injection Prevention** - Parameterized queries via SQLx
- **CORS Protection** - Configurable cross-origin resource sharing
- **Input Validation** - Server-side validation for all user inputs

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the project
2. Create your feature branch (`git checkout -b feature/AmazingFeature`)
3. Commit your changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🙏 Acknowledgments

- Built with ❤️ using [Rust](https://www.rust-lang.org/)
- Inspired by modern chat applications and real-time communication needs
- Special thanks to the Rust community for excellent documentation and tools

## 📞 Contact

- **GitHub**: [@TechieQuokka](https://github.com/TechieQuokka)
- **Project Link**: [https://github.com/TechieQuokka/chat-alpha](https://github.com/TechieQuokka/chat-alpha)

---

⭐ **Star this repository if you found it helpful!**