# PostgreSQL Database Browser

A desktop GUI application for browsing and querying PostgreSQL databases, built with Rust and egui.

## Features

- **Connection Management**: Save and manage multiple database connections with optional encrypted password storage
- **Schema Browser**: Tree view of schemas, tables, views, and their columns
- **SQL Editor**: Multiline editor with code highlighting for writing queries
- **Query Results**: Paginated table view with editable cells
- **Async Architecture**: Non-blocking database operations using tokio

## Screenshots

The application consists of two main screens:

1. **Connect Screen**: Manage saved connections, test connectivity, and connect to databases
2. **Browser Screen**: Browse schema, execute queries, and view results

## Installation

### Requirements

- Rust 1.92.0 or later
- PostgreSQL server to connect to

### Build from Source

```bash
# Clone the repository
git clone <repository-url>
cd ron_data

# Build release version
cargo build --release

# Run the application
cargo run
```

The compiled binary will be available at `target/release/ron_data` (or `ron_data.exe` on Windows).

## Usage

### First Run

1. Launch the application
2. Click "New" to create a new connection
3. Enter connection details:
   - **Name**: Display name for the connection
   - **Host**: PostgreSQL server hostname or IP
   - **Port**: Server port (default: 5432)
   - **Database**: Database name
   - **Username**: Your PostgreSQL username
   - **Password**: Your PostgreSQL password (optional, can be entered at connect time)
   - **Use SSL**: Enable SSL connection
4. Click "Test" to verify the connection
5. Check "Save Password" if you want to store the password (encrypted)
6. Click "Save" to store the connection

### Connecting to a Database

1. Select a saved connection from the list
2. Click "Connect" (or "Test Connection" to verify without connecting)
3. If no password was saved, you'll be prompted to enter it

### Browsing Schema

- The left panel shows the database schema tree
- Expand schemas to see tables and views
- Click on a table to auto-generate a SELECT query
- Double-click a table to view its column structure

### Executing Queries

1. Enter your SQL query in the editor (top panel)
2. Click "▶ Execute" or use the button in the toolbar
3. Results appear in the table below
4. Use pagination controls to navigate large result sets

### Supported SQL Operations

- **SELECT**: Query data with paginated results
- **INSERT**: Add new rows
- **UPDATE**: Modify existing data
- **DELETE**: Remove rows
- **DDL**: CREATE, ALTER, DROP statements

## Configuration

### Connection Files

Connection configurations are stored in:

- **Windows**: `%APPDATA%\ron_data\connections.toml`
- **macOS**: `~/Library/Application Support/ron_data/connections.toml`
- **Linux**: `~/.config/ron_data/connections.toml`

### Password Storage

Passwords are stored with **AES-256-GCM encryption** using a two-part security system:

1. **Master Key**: Stored in the system keyring (Windows Credential Manager / macOS Keychain / Linux Secret Service)
2. **Encrypted Password**: Stored in the connections.toml file, encrypted with the master key

This design ensures that:
- Even if the config file is copied, passwords cannot be decrypted without the master key
- The master key alone cannot reveal passwords without the encrypted data
- You can choose not to save passwords by unchecking "Save Password" when creating/editing a connection

## Architecture

The application uses a multi-threaded architecture:

- **Main Thread**: Runs the egui immediate-mode GUI
- **Database Thread**: Async tokio runtime for database operations
- **Message Passing**: Commands and results communicated via channels

## Dependencies

- [egui](https://github.com/emilk/egui) - Immediate mode GUI library
- [tokio](https://tokio.rs/) - Async runtime
- [tokio-postgres](https://docs.rs/tokio-postgres/) - Async PostgreSQL driver
- [serde](https://serde.rs/) + [toml](https://github.com/toml-rs/toml) - Configuration serialization
- [aes-gcm](https://docs.rs/aes-gcm/) - AES-256-GCM encryption for password storage
- [keyring](https://docs.rs/keyring/) - System keyring integration for secure key storage

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- Built with [egui](https://github.com/emilk/egui) and [eframe](https://docs.rs/eframe/)
- Inspired by pgAdmin and other database management tools
