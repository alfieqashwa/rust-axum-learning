use axum::{
    routing::{get, post, put, delete},
    Router,
    extract::{Path, State},
    Json,
};
use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};

#[derive(Serialize, Deserialize, Clone)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
}

type TodoStore = Arc<Mutex<Vec<Todo>>>;

fn generate_id(todos: &Vec<Todo>) -> u32 {
    todos.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

// GET /todos - list all
async fn list_todos(State(store): State<TodoStore>) -> Json<Vec<Todo>> {
    Json(store.lock().unwrap().clone())
}

// POST /todos - create
async fn create_todo(State(store): State<TodoStore>, Json(mut todo): Json<Todo>) -> Json<Todo> {
    let mut todos = store.lock().unwrap();
    todo.id = generate_id(&todos);
    todo.completed = false;
    todos.push(todo.clone());
    Json(todo)
}

// PUT /todos/:id - update
async fn update_todo(
    State(store): State<TodoStore>,
    Path(id): Path<u32>,
    Json(update): Json<Todo>,
) -> Json<Todo> {
    let mut todos = store.lock().unwrap();
    if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
        todo.title = update.title;
        todo.completed = update.completed;
        return Json(todo.clone());
    }
    Json(Todo { id: 0, title: String::new(), completed: false })
}

// DELETE /todos/:id - delete
async fn delete_todo(State(store): State<TodoStore>, Path(id): Path<u32>) {
    let mut todos = store.lock().unwrap();
    todos.retain(|t| t.id != id);
}

#[tokio::main]
async fn main() {
    let store = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/{id}", put(update_todo).delete(delete_todo))
        .with_state(store);

    let addr = "0.0.0.0:3000";
    println!("🚀 Server running on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}