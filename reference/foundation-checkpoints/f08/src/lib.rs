pub struct Task {
    pub title: String,
    pub done: bool,
}

pub trait Summary {
    fn summary(&self) -> String;
}

impl Summary for Task {
    fn summary(&self) -> String {
        if self.done {
            format!("done: {}", self.title)
        } else {
            format!("open: {}", self.title)
        }
    }
}
