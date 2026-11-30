pub fn length(text: &str) -> usize {
    text.len()
}

pub fn push_item(items: &mut Vec<String>, item: &str) {
    items.push(item.to_string());
}
