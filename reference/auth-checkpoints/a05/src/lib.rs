#[derive(Debug, Clone)]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub done: bool,
}

pub fn toggle(todos: &mut [Todo], user_id: i64, id: i64) -> bool {
    let Some(todo) = todos
        .iter_mut()
        .find(|todo| todo.id == id && todo.user_id == user_id)
    else {
        return false;
    };
    todo.done = !todo.done;
    true
}
