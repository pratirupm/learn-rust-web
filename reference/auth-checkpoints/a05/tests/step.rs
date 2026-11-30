fn todo(id: i64, user_id: i64) -> auth_a05::Todo {
    auth_a05::Todo {
        id,
        user_id,
        title: "task".to_string(),
        done: false,
    }
}

#[test]
fn one_user_cannot_toggle_another_users_todo() {
    let mut todos = vec![todo(1, 1), todo(2, 2)];
    assert!(auth_a05::toggle(&mut todos, 1, 1));
    assert!(!auth_a05::toggle(&mut todos, 1, 2));
    assert!(!todos[1].done);
}
