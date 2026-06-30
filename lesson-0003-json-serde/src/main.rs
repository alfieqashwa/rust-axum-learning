use axum::{
    routing::{get, post},
    Router,
    extract::Json,
};
use serde::{Serialize, Deserialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
}

type TodoStore = Mutex<Vec<Todo>>;

fn generate_id(todos: &[Todo]) -> u32 {
    todos.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

// GET /todos → return semua todo sebagai JSON
async fn list_todos(axum::extract::State(store): axum::extract::State<TodoStore>) -> Json<Vec<Todo>> {
    let todos = store.lock().unwrap();
    Json(todos.clone())
}

// POST /todos → terima JSON body, tambah todo baru
async fn create_todo(
    axum::extract::State(store): axum::extract::State<TodoStore>,
    Json(mut todo): Json<Todo>,
) -> Json<Todo> {
    let mut todos = store.lock().unwrap();
    todo.id = generate_id(&todos);
    todo.completed = false;
    todos.push(todo.clone());
    Json(todo)
}

#[tokio::main]
async fn main() {
    let store = TodoStore::new(Vec::new());

    let app = Router::new()
        .route("/todos", get(list_todos).post(create_todo))
        .with_state(store);

    let addr = "0.0.0.0:3000";
    println!("🚀 Todo API running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
