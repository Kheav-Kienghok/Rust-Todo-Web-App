# Rust To-Do Web App (Beginner Project)

A small web application written in Rust. It shows a to-do list page in your browser and has a simple JSON API behind it. It is built to help you understand **how a Rust web server works**, with no Makefile or scripts: just `cargo` commands.

- Language: Rust
- Web framework: [Axum](https://github.com/tokio-rs/axum)
- Storage: in memory (the list resets when you stop the server)

---

## 1. Install Rust

Rust is installed with **rustup**, the official installer. It installs everything you need: `rustc` (compiler), `cargo` (build tool and package manager), and `rustup` (updater).

### Linux / macOS / WSL

1. Install a C linker/compiler first (Rust needs one):

   ```bash
   # Ubuntu / Debian / WSL
   sudo apt update && sudo apt install -y build-essential curl

   # Fedora / RHEL / AlmaLinux
   sudo dnf install -y gcc curl

   # Arch
   sudo pacman -S --needed base-devel curl

   # macOS
   xcode-select --install
   ```

2. Install Rust:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

   Press `1` (default installation) when asked.

3. Load Rust into your current terminal (or just open a new terminal):

   ```bash
   . "$HOME/.cargo/env"
   ```

### Windows (native)

1. Download and run **rustup-init.exe** from https://rustup.rs
2. If it asks for the **Visual Studio C++ Build Tools**, accept and install them (choose "Desktop development with C++").
3. Choose the default installation, then **close and reopen** PowerShell.

> Tip: on Windows you can also use WSL (Ubuntu) and follow the Linux steps above.

### Check that it works

```bash
rustc --version
cargo --version
```

You should see version numbers for both. This project needs Rust 1.75 or newer. To update later:

```bash
rustup update
```

---

## 2. Get the project

Unzip the project and open a terminal inside the folder:

```bash
cd rust-todo-web
```

Folder layout:

```
rust-todo-web/
├── Cargo.toml          # project settings and dependencies
├── README.md           # this file
├── .gitignore
├── src/
│   └── main.rs         # the whole server code
└── static/
    └── index.html      # the web page (HTML + CSS + JavaScript)
```

---

## 3. Run it

```bash
cargo run
```

The first time, Cargo downloads the dependencies and compiles them. This can take a minute or two. Later runs are much faster.

When it is ready you will see:

```
Server running at http://127.0.0.1:3000
```

Open **http://127.0.0.1:3000** in your browser.

To stop the server, press `Ctrl + C` in the terminal.

---

## 4. Use it

### In the browser

- Type a task and click **Add**.
- Click a task's text to mark it done (click again to undo).
- Click **Delete** to remove it.

### With the API (optional, using curl)

Open a second terminal while the server is running.

```bash
# Health check
curl http://127.0.0.1:3000/health

# List all to-dos
curl http://127.0.0.1:3000/api/todos

# Add a to-do
curl -X POST http://127.0.0.1:3000/api/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "Learn Rust"}'

# Toggle done / not done for to-do with id 1
curl -X PATCH http://127.0.0.1:3000/api/todos/1

# Delete to-do with id 1
curl -X DELETE http://127.0.0.1:3000/api/todos/1
```

On Windows PowerShell, use `curl.exe` instead of `curl`, and put the JSON on one line:

```powershell
curl.exe -X POST http://127.0.0.1:3000/api/todos -H "Content-Type: application/json" -d "{\"title\": \"Learn Rust\"}"
```

### Routes

| Method | URL               | What it does                  |
|--------|-------------------|-------------------------------|
| GET    | `/`               | Shows the web page            |
| GET    | `/health`         | Returns `ok`                  |
| GET    | `/api/todos`      | Lists all to-dos (JSON)       |
| POST   | `/api/todos`      | Creates a to-do               |
| PATCH  | `/api/todos/:id`  | Toggles done / not done       |
| DELETE | `/api/todos/:id`  | Deletes a to-do               |

---

## 5. How the code works (`src/main.rs`)

Read the file from top to bottom. The main ideas:

1. **Structs** (`Todo`, `NewTodo`, `AppState`) describe the data. `#[derive(Serialize)]` / `#[derive(Deserialize)]` let serde convert them to and from JSON automatically.
2. **Shared state**: `Arc<Mutex<AppState>>` holds the list in memory. `Arc` lets many requests share it, and `Mutex` makes sure only one changes it at a time.
3. **`#[tokio::main]`** turns `main` into an async function. Tokio is the engine that runs many requests at the same time.
4. **Router**: `Router::new().route("/api/todos", get(...).post(...))` connects a URL and an HTTP method to a handler function.
5. **Handlers** are `async fn` functions. Axum gives them what they ask for in their arguments:
   - `State(state)` gives the shared data
   - `Path(id)` reads `:id` from the URL
   - `Json(payload)` reads the JSON request body
6. **Return types**: a handler returns something Axum can turn into a response, such as `Json<Vec<Todo>>`, a `StatusCode`, or `Result<..., StatusCode>` (success or an error code).
7. **`include_str!`** embeds `static/index.html` inside the program at compile time, so you only need the single compiled file to run the server.

The browser page (`static/index.html`) uses JavaScript `fetch()` to call the same API shown above.

---

## 6. Useful Cargo commands

```bash
cargo run              # build and run
cargo build            # build only (debug)
cargo build --release  # build optimized binary in target/release/
cargo check            # quickly check for errors without building
cargo fmt              # auto-format the code
cargo clippy           # lint: friendly suggestions to improve code
cargo clean            # delete the target/ build folder
```

After `cargo build --release`, you can run the program directly:

```bash
./target/release/rust-todo-web          # Linux / macOS / WSL
.\target\release\rust-todo-web.exe      # Windows
```

> Important: if you edit `static/index.html`, you must rebuild (`cargo run` again), because the file is embedded at compile time.

---

## 7. Try changing things (exercises)

1. Change the port from `3000` to `8080` in `main()`.
2. Change the title text in `static/index.html` and rerun.
3. Add a `/api/count` route that returns how many to-dos exist.
4. Add a `created_at` or `priority` field to `Todo`.
5. Save the to-dos to a JSON file so they survive a restart (look at `serde_json` and `std::fs`).
6. Make the server reachable from other devices: change `[127, 0, 0, 1]` to `[0, 0, 0, 0]` (then open `http://<your-ip>:3000`; only do this on a network you trust).

---

## 8. Troubleshooting

| Problem | Fix |
|---------|-----|
| `cargo: command not found` | Open a new terminal, or run `. "$HOME/.cargo/env"` (Linux/macOS/WSL). |
| `linker 'cc' not found` (Linux) | Install build tools: `sudo apt install build-essential`. |
| `link.exe not found` (Windows) | Install the Visual Studio C++ Build Tools, then reopen the terminal. |
| `could not bind to port 3000` | Another program uses the port. Stop it or change the port in `main.rs`. |
| Dependency download is slow or fails | Check your internet connection and run `cargo run` again. |
| Compile error about a version | Run `rustup update` to get the latest Rust. |
| Page shows old content | Stop the server and run `cargo run` again so it rebuilds. |

---

## 9. Where to learn more

- The Rust Book: https://doc.rust-lang.org/book/
- Rust by Example: https://doc.rust-lang.org/rust-by-example/
- Axum docs: https://docs.rs/axum
- Rustlings (small exercises): https://github.com/rust-lang/rustlings
