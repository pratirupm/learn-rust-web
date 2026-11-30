fn task(title: &str, done: bool) -> foundation_f05::Task {
    foundation_f05::Task {
        title: title.to_string(),
        done,
    }
}

#[test]
fn filter_matches_open_and_done() {
    assert!(foundation_f05::Filter::Active.matches(&task("milk", false)));
    assert!(!foundation_f05::Filter::Active.matches(&task("milk", true)));
    assert!(foundation_f05::Filter::Done.matches(&task("milk", true)));
}
