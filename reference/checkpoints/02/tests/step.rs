use todo_web::domain::{Filter, Todo, apply_filter, counts};

fn todo(id: i64, title: &str, done: bool) -> Todo {
    Todo {
        id,
        title: title.to_string(),
        done,
    }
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
