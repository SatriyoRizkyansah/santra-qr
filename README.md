# QR Printer App - Antrian Otomatis

Aplikasi desktop native untuk mencetak QR code dan mengelola sistem antrian otomatis menggunakan **Rust** dan **Iced GUI Framework**.

## 🎯 Features

### 1. **Login Screen**

- Username dan password validation
- Error messaging
- Clean, minimal UI design

### 2. **Dashboard (Test QR)**

- Generate QR code dari text input
- Real-time QR preview
- Printer selection
- Print history tracking
- Statistics (total printed)

### 3. **Queue Service (Antrian Otomatis)**

- 4 kategori layanan dengan icon unik
- Take/ambil antrian otomatis
- Generate unique ticket number dengan QR code
- Print ticket dengan printer selector modal
- Current queue list dengan status management
- Cancel ticket option

### 4. **Advanced Features**

- State-based navigation
- Async QR generation
- In-memory data persistence
- Responsive UI dengan window resize support
- Color-coded category system
- User-friendly error handling

## 🏗️ Project Structure

```
src/
├── main.rs                      # Application entry point
├── app.rs                       # State management & message system
├── screens/                     # UI screens
│   ├── login.rs               # Login screen
│   ├── dashboard.rs           # QR generation dashboard
│   └── queue_service.rs       # Queue management system
├── components/                  # Reusable UI components
│   ├── button.rs              # Button components
│   ├── card.rs                # Card container
│   └── input.rs               # Input field components
├── models/                      # Data structures
│   ├── queue.rs               # Queue ticket & category models
│   └── printer.rs             # Printer models
├── services/                    # Business logic
│   └── qr_service.rs          # QR generation & utilities
├── styles/                      # Theme & colors
│   └── colors.rs              # Color palette
└── utils/                       # Helper utilities
    └── constants.rs           # App constants & spacing
```

## 🚀 Getting Started

### Prerequisites

- Rust 1.70+ ([Install Rust](https://rustup.rs/))
- Linux/macOS/Windows with display server

### Installation & Running

```bash
# Clone or navigate to project directory
cd qr-printer-iced

# Run in development mode
cargo run

# Build release version
cargo build --release

# Run release binary
./target/release/qr-printer-iced
```

## 📋 Default Credentials

For demo purposes:

- **Username:** any non-empty string
- **Password:** minimum 3 characters

## 🎨 Color Palette

| Color       | RGB Value       | Hex     |
| ----------- | --------------- | ------- |
| Blue 500    | (61, 132, 167)  | #3D84A7 |
| Blue 600    | (71, 70, 109)   | #47466D |
| Cyan 500    | (70, 205, 207)  | #46CDCF |
| Light Green | (171, 238, 216) | #ABEED8 |

## 📦 Dependencies

- **iced** (0.12) - GUI Framework
- **qrcode** (0.13) - QR code generation
- **image** (0.24) - Image processing
- **chrono** (0.4) - Time utilities
- **serde** (1.0) - Serialization
- **uuid** (1.0) - Unique ID generation

## 🔄 State Management

The app uses a message-driven architecture:

```
User Action → Message → AppState::update() → View Re-render
```

### Key Messages:

- `LoginPressed` - Validate credentials
- `GenerateQR` - Generate QR code
- `TakeQueue(category)` - Ambil antrian
- `PrintTicket(index)` - Open printer selector
- `ConfirmPrint` - Execute print

## 🎯 Key Components

### AppState

Main application state containing:

- Current screen
- User information
- Queue tickets
- Print history
- UI state (modals, selections)

### Message Enum

Defines all possible actions:

- Navigation messages
- Data input messages
- Action messages (print, take queue)
- State modification messages

## 💡 Usage Examples

### Login

1. Enter username (any non-empty)
2. Enter password (min 3 chars)
3. Click "Login"

### Generate QR

1. Enter text/URL/data
2. QR preview updates automatically
3. Select printer
4. Click "Generate QR"
5. Click "Cetak QR Code" to print

### Take Queue

1. Go to "Queue Service" tab
2. Click "Ambil Antrian" on desired category
3. Ticket added to "Antrian Saya"
4. Click "Print" to select printer and print

## 🔧 Development

### Adding New Features

1. **Add Data Model:**

```rust
// models/new_model.rs
#[derive(Debug, Clone)]
pub struct NewModel {
    pub id: String,
    // ... fields
}
```

2. **Add Message:**

```rust
// app.rs
pub enum Message {
    NewAction(String),
}
```

3. **Handle Update:**

```rust
// app.rs
Message::NewAction(data) => {
    // handle state update
}
```

4. **Update View:**

```rust
// screens/screen.rs
// Add UI elements in view function
```

## 📱 Window Configuration

- **Default Size:** 1400x900px
- **Resizable:** Yes
- **Title:** "QR Printer App - Antrian Otomatis"

## 🐛 Troubleshooting

### Build Fails

- Ensure Rust 1.70+ is installed: `rustc --version`
- Clear cargo cache: `cargo clean && cargo build`

### GUI doesn't appear

- Ensure X11 or Wayland display server is running
- Check system dependencies for graphics libraries

### QR Not Generating

- Verify input is not empty
- Check console for error messages

## 📝 Notes

- All data is stored in memory (application session)
- Printer list is hardcoded (easy to integrate with actual printers)
- QR codes are generated using `qrcode` crate and converted to PNG

## 🎓 Learning Resources

- [Iced Documentation](https://docs.rs/iced/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Guide](https://doc.rust-lang.org/cargo/)

## 📄 License

MIT License - Feel free to modify and distribute

## 👤 Author

Created with ❤️ using Rust & Iced Framework

---

**Last Updated:** December 24, 2025
