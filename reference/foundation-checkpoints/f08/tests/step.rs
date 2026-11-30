use foundation_f08::{Summary, Task};

#[test]
fn traits_share_behavior() {
    let task = Task {
        title: "milk".to_string(),
        done: false,
    };
    assert_eq!(task.summary(), "open: milk");
}
