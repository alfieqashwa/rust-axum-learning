struct Todo {
    id: u32,
    title: String,
    completed: bool,
}

enum TodoAction {
    Create(String),
    Complete(u32),
    Delete(u32),
    List,
}

/// Generate unique ID: max existing ID + 1, atau 1 jika vec kosong.
fn generate_id(todos: &[Todo]) -> u32 {
    todos.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

fn process_action(action: TodoAction, todos: &mut Vec<Todo>) {
    match action {
        TodoAction::Create(title) => {
            let id = generate_id(todos);
            todos.push(Todo {
                id,
                title,
                completed: false,
            });
            println!("✔ Created todo #{}", id);
        }
        TodoAction::Complete(id) => {
            if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
                todo.completed = true;
                println!("✔ Completed todo #{}", id);
            } else {
                println!("✗ Todo #{} not found", id);
            }
        }
        TodoAction::Delete(id) => {
            let before = todos.len();
            todos.retain(|t| t.id != id);
            if todos.len() < before {
                println!("✔ Deleted todo #{}", id);
            } else {
                println!("✗ Todo #{} not found", id);
            }
        }
        TodoAction::List => {
            if todos.is_empty() {
                println!("(no todos yet)");
            } else {
                for todo in todos {
                    let status = if todo.completed { "✔" } else { "☐" };
                    println!("{} #{}  {}", status, todo.id, todo.title);
                }
            }
        }
    }
}

fn main() {
    let mut todos: Vec<Todo> = Vec::new();

    process_action(TodoAction::Create(String::from("Learn Rust")), &mut todos);
    process_action(TodoAction::Create(String::from("Build an API")), &mut todos);
    process_action(TodoAction::Complete(1), &mut todos);
    process_action(TodoAction::Delete(99), &mut todos);
    process_action(TodoAction::List, &mut todos);
}
