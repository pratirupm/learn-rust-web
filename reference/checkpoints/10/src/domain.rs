use serde::Deserialize;

pub const MAX_TITLE_LEN: usize = 200;

#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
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

pub fn validate_title(raw: &str) -> Result<String, String> {
    let title = raw.trim();

    if title.is_empty() {
        return Err("Task cannot be empty.".to_string());
    }

    if title.chars().count() > MAX_TITLE_LEN {
        return Err(format!(
            "Task is too long (max {MAX_TITLE_LEN} characters)."
        ));
    }

    Ok(title.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn todo(id: i64, title: &str, done: bool) -> Todo {
        Todo {
            id,
            title: title.to_string(),
            done,
        }
    }

    #[test]
    fn title_is_trimmed() {
        assert_eq!(validate_title("  buy milk  ").unwrap(), "buy milk");
    }

    #[test]
    fn empty_title_is_rejected() {
        assert_eq!(validate_title("   ").unwrap_err(), "Task cannot be empty.");
    }

    #[test]
    fn too_long_title_is_rejected() {
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        assert!(validate_title(&long).unwrap_err().contains("too long"));
    }

    #[test]
    fn filters_match_the_right_todos() {
        let open = todo(1, "open", false);
        let closed = todo(2, "closed", true);

        assert!(Filter::All.matches(&open));
        assert!(Filter::Active.matches(&open));
        assert!(!Filter::Done.matches(&open));
        assert!(Filter::Done.matches(&closed));
        assert!(!Filter::Active.matches(&closed));
    }

    #[test]
    fn counts_and_filtering_agree() {
        let todos = vec![todo(1, "a", false), todo(2, "b", true), todo(3, "c", false)];

        let counts = counts(&todos);
        assert_eq!(counts.active, 2);
        assert_eq!(counts.done, 1);
        assert_eq!(counts.total, 3);

        let active = apply_filter(todos, Filter::Active);
        assert_eq!(active.len(), 2);
        assert!(active.iter().all(|todo| !todo.done));
    }
}
