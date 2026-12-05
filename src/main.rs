// A tiny to-do web app written in Rust using the Axum framework.
// Data is stored in memory, so it is reset every time the server restarts.

use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::{get, patch},
    Json, Router,
};
use serde::{Deserialize, Serialize};

// ---------- Data types ----------

// One to-do item. `Serialize` lets us turn it into JSON.
#[derive(Clone, Serialize)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}

// The JSON body we expect when creating a to-do: {"title": "..."}
// `Deserialize` lets us turn JSON into this struct.
#[derive(Deserialize)]
struct NewTodo {
    title: String,
}

// Everything the app remembers while running.
struct AppState {
    todos: Vec<Todo>,
    next_id: u32,
}

// Shared between all requests. Arc = shared ownership, Mutex = one writer at a time.
type SharedState = Arc<Mutex<AppState>>;

// ---------- Entry point ----------

#[tokio::main]
async fn main() {
    let state: SharedState = Arc::new(Mutex::new(AppState {
        todos: vec![Todo {
            id: 1,
            title: "Read the README".to_string(),
            done: false,
        }],
        next_id: 2,
    }));

    // Map URLs (routes) to handler functions.
    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/api/todos", get(list_todos).post(add_todo))
        .route("/api/todos/:id", patch(toggle_todo).delete(delete_todo))
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("could not bind to port 3000 (is it already in use?)");

    println!("Server running at http://{}", addr);
    axum::serve(listener, app).await.expect("server error");
}

// ---------- Handlers ----------

// GET /  -> the web page (HTML file is embedded into the program at build time)
async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

// GET /health  -> simple check that the server is alive
async fn health() -> &'static str {
    "ok"
}

// GET /api/todos  -> list all to-dos as JSON
async fn list_todos(State(state): State<SharedState>) -> Json<Vec<Todo>> {
    let state = state.lock().unwrap();
    Json(state.todos.clone())
}

// POST /api/todos  -> create a to-do
async fn add_todo(
    State(state): State<SharedState>,
    Json(payload): Json<NewTodo>,
) -> Result<(StatusCode, Json<Todo>), (StatusCode, String)> {
    let title = payload.title.trim().to_string();
    if title.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "title must not be empty".to_string()));
    }

    let mut state = state.lock().unwrap();
    let todo = Todo {
        id: state.next_id,
        title,
        done: false,
    };
    state.next_id += 1;
    state.todos.push(todo.clone());

    Ok((StatusCode::CREATED, Json(todo)))
}

// PATCH /api/todos/:id  -> flip done / not done
async fn toggle_todo(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
) -> Result<Json<Todo>, StatusCode> {
    let mut state = state.lock().unwrap();
    match state.todos.iter_mut().find(|t| t.id == id) {
        Some(todo) => {
            todo.done = !todo.done;
            Ok(Json(todo.clone()))
        }
        None => Err(StatusCode::NOT_FOUND),
    }
}

// DELETE /api/todos/:id  -> remove a to-do
async fn delete_todo(State(state): State<SharedState>, Path(id): Path<u32>) -> StatusCode {
    let mut state = state.lock().unwrap();
    let before = state.todos.len();
    state.todos.retain(|t| t.id != id);
    if state.todos.len() < before {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}
