#[derive(Debug, Clone, PartialEq)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Active,
    Done,
}

impl Filter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Active => "active",
            Self::Done => "done",
        }
    }

    pub fn matches(self, todo: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !todo.done,
            Self::Done => todo.done,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub active: usize,
    pub done: usize,
    pub total: usize,
}

pub fn counts(todos: &[Todo]) -> Counts {
    let done = todos.iter().filter(|todo| todo.done).count();
    Counts {
        active: todos.len() - done,
        done,
        total: todos.len(),
    }
}

pub fn apply_filter(todos: Vec<Todo>, filter: Filter) -> Vec<Todo> {
    todos
        .into_iter()
        .filter(|todo| filter.matches(todo))
        .collect()
}
