# Santra QR - Sistem Antrian Otomatis dengan QR Code

## 📋 Deskripsi

**Santra QR** adalah aplikasi desktop native untuk mengelola sistem antrian otomatis dengan fitur QR code printing. Aplikasi ini dibangun dengan **Rust** dan **Iced GUI Framework** untuk performance tinggi dan user experience yang responsif.

Backend API akan diintegrasikan dengan **Laravel** untuk data persistence dan business logic yang lebih kompleks.

---

## 🏗️ Architecture

```
┌─────────────────────────────────────────────┐
│                                             │
│    Santra QR Desktop (Rust + Iced)         │
│    ├─ GUI Framework (Iced 0.12)            │
│    ├─ QR Code Generation (qrcode crate)    │
│    └─ State Management (Message-driven)    │
│                                             │
└────────────────┬────────────────────────────┘
                 │
                 │ HTTP/REST API
                 │ (Future Integration)
                 ▼
┌─────────────────────────────────────────────┐
│                                             │
│    Laravel Backend API (Coming Soon)       │
│    ├─ Database (MySQL/PostgreSQL)          │
│    ├─ Authentication & Authorization       │
│    ├─ Business Logic                       │
│    └─ Printer Management                   │
│                                             │
└─────────────────────────────────────────────┘
```

---

## 📂 Project Structure

```
santra-qr/
├── src/
│   ├── main.rs                  # Entry point
│   ├── app.rs                   # State management
│   ├── screens/                 # UI Screens
│   │   ├── login.rs            # Login screen
│   │   ├── dashboard.rs        # QR generation
│   │   └── queue_service.rs    # Queue management
│   ├── components/              # Reusable UI components
│   │   ├── button.rs
│   │   ├── card.rs
│   │   └── input.rs
│   ├── models/                  # Data structures
│   │   ├── queue.rs
│   │   └── printer.rs
│   ├── services/                # Business logic
│   │   └── qr_service.rs
│   ├── styles/                  # Theme & colors
│   │   └── colors.rs
│   └── utils/                   # Constants
│       └── constants.rs
│
├── Cargo.toml                   # Rust dependencies
├── Cargo.lock                   # Dependency lock file
│
├── README.md                    # Full documentation
├── QUICKSTART.md                # Usage guide
├── IMPLEMENTATION.md            # Implementation details
├── PROJECT_COMPLETE.md          # Project summary
├── RUST_ICED_PROMPT.md         # Original requirements
│
└── .gitignore                   # Git ignore rules
```

---

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Linux/macOS/Windows with display server

### Build & Run

```bash
# Navigate to project
cd /home/satriyo/development/collage/santra-qr

# Development mode (faster iteration)
cargo run

# Release mode (optimized)
cargo build --release
./target/release/qr-printer-iced
```

### Login

Use any credentials:

- **Username:** any non-empty string (e.g., `admin`)
- **Password:** minimum 3 characters (e.g., `password`)

---

## ✨ Features

### Current (Desktop App - Rust + Iced)

- ✅ User authentication
- ✅ QR code generation
- ✅ Queue ticket management
- ✅ Printer selection & printing
- ✅ Print history tracking
- ✅ Responsive UI with modal dialogs
- ✅ Real-time QR preview

### Coming Soon (Laravel Backend API)

- 🔄 Database persistence (MySQL/PostgreSQL)
- 🔄 User authentication & authorization
- 🔄 Queue data synchronization
- 🔄 Print job management
- 🔄 Analytics & reporting
- 🔄 Multi-location support
- 🔄 Mobile app integration

---

## 📊 Project Statistics

| Metric                | Value       |
| --------------------- | ----------- |
| **Language**          | Rust        |
| **GUI Framework**     | Iced 0.12.1 |
| **Total LOC**         | 1,069 lines |
| **Number of Modules** | 12          |
| **Number of Screens** | 3           |
| **Build Status**      | ✅ 0 Errors |
| **Binary Size**       | ~15MB       |

---

## 🛠️ Technology Stack

### Frontend (Desktop)

- **Rust** - Type-safe systems programming language
- **Iced** - Elm-inspired GUI framework
- **qrcode** - QR code generation
- **image** - Image processing
- **chrono** - Date/time utilities
- **serde** - Serialization framework
- **uuid** - Unique identifier generation

### Backend (Planned)

- **Laravel** - PHP web framework
- **MySQL/PostgreSQL** - Database
- **Laravel Sanctum** - API token authentication
- **Queue** - Job queue system

---

## 📝 API Integration Plan

### Step 1: Create Laravel Backend

```bash
composer create-project laravel/laravel santra-api
cd santra-api
php artisan make:model Queue -mc
```

### Step 2: Setup Database Schema

```sql
-- Queues table
CREATE TABLE queues (
  id UUID PRIMARY KEY,
  category VARCHAR(50),
  ticket_number INT,
  qr_data TEXT,
  status VARCHAR(50),
  created_at TIMESTAMP,
  updated_at TIMESTAMP
);

-- Print history table
CREATE TABLE print_history (
  id UUID PRIMARY KEY,
  queue_id UUID,
  printer_name VARCHAR(100),
  printed_at TIMESTAMP
);
```

### Step 3: Integrate with Rust App

```rust
// qr_service.rs akan add HTTP client
use reqwest;

pub async fn sync_queue_with_backend(ticket: QueueTicket) {
    // POST to Laravel API
    // GET queue updates
}
```

---

## 📚 Documentation

| File                    | Purpose                |
| ----------------------- | ---------------------- |
| **README.md**           | Complete documentation |
| **QUICKSTART.md**       | Usage guide & examples |
| **IMPLEMENTATION.md**   | Implementation details |
| **PROJECT_COMPLETE.md** | Project summary        |
| **RUST_ICED_PROMPT.md** | Original specification |

---

## 🔄 Development Workflow

### Running Development Build

```bash
cargo run
```

### Building Release

```bash
cargo build --release
./target/release/qr-printer-iced
```

### Adding New Feature

1. Create new message in `app.rs`
2. Add state handling in `update()` function
3. Create UI component in `screens/` or `components/`
4. Update styles in `styles/colors.rs` if needed

### Code Structure

**State Machine Pattern:**

```
User Input → Message → AppState::update() → Re-render View
```

**Module Organization:**

- `main.rs` - Application entry point
- `app.rs` - State management & messages
- `screens/` - Complete screens
- `components/` - Reusable UI components
- `models/` - Data structures
- `services/` - Business logic
- `styles/` - Theme & colors
- `utils/` - Constants & helpers

---

## 🎯 Next Phase: Laravel Backend

### Create API Endpoints

```
POST   /api/auth/login           - User authentication
POST   /api/queues               - Create new queue ticket
GET    /api/queues               - Get all queues
GET    /api/queues/{id}          - Get specific queue
PUT    /api/queues/{id}          - Update queue status
DELETE /api/queues/{id}          - Cancel queue ticket
POST   /api/print-history        - Record print event
GET    /api/print-history        - Get print history
POST   /api/sync                 - Sync Rust app with backend
```

### Update Rust App

```rust
// Add HTTP client
cargo add reqwest tokio

// In qr_service.rs or new api_client.rs
pub async fn post_queue_to_backend(ticket: QueueTicket) -> Result<()> {
    let client = reqwest::Client::new();
    client.post("http://api.localhost/api/queues")
        .json(&ticket)
        .send()
        .await?;
    Ok(())
}
```

---

## 🚀 Deployment

### Desktop App

1. Build release: `cargo build --release`
2. Binary at: `target/release/qr-printer-iced`
3. Distribute to end users

### Laravel Backend (Future)

1. Deploy on cloud server (AWS, Azure, DigitalOcean)
2. Setup database
3. Configure environment variables
4. Run migrations

---

## 🐛 Troubleshooting

### Build Issues

```bash
# Clean build
cargo clean
cargo build --release
```

### Runtime Issues

- Check GUI backend (X11/Wayland on Linux)
- Update graphics drivers
- Review error messages in console

---

## 📞 Contact & Support

For questions about:

- **Desktop App**: Check `README.md` or `QUICKSTART.md`
- **Architecture**: See `IMPLEMENTATION.md`
- **Original Spec**: Review `RUST_ICED_PROMPT.md`

---

## 📅 Project Timeline

| Phase                    | Status      | Description           |
| ------------------------ | ----------- | --------------------- |
| **Phase 1: Desktop App** | ✅ Complete | Rust + Iced GUI       |
| **Phase 2: Backend API** | 🔄 Planned  | Laravel REST API      |
| **Phase 3: Integration** | 🔄 Planned  | Sync Rust ↔ Laravel   |
| **Phase 4: Mobile App**  | 🔄 Planned  | Cross-platform client |
| **Phase 5: Analytics**   | 🔄 Planned  | Reporting dashboard   |

---

## 📄 License

MIT License - Open source & free to use/modify

---

**Last Updated:** December 24, 2025
**Current Status:** ✅ Desktop App Complete | Backend Planned
