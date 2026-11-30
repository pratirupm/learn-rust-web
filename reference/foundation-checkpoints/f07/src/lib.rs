#[derive(Debug, Clone)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

pub fn open_titles(tasks: &[Task]) -> Vec<String> {
    tasks
        .iter()
        .filter(|task| !task.done)
        .map(|task| task.title.clone())
        .collect()
}

pub fn done_count(tasks: &[Task]) -> usize {
    tasks.iter().filter(|task| task.done).count()
}
