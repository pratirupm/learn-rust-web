fn task(title: &str, done: bool) -> foundation_f07::Task {
    foundation_f07::Task {
        title: title.to_string(),
        done,
    }
}

#[test]
fn iterators_filter_and_count() {
    let tasks = vec![task("milk", false), task("rust", true), task("ship", false)];
    assert_eq!(
        foundation_f07::open_titles(&tasks),
        vec!["milk".to_string(), "ship".to_string()]
    );
    assert_eq!(foundation_f07::done_count(&tasks), 1);
}
