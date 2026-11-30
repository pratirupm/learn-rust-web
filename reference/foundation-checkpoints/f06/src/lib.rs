pub const MAX_TITLE_LEN: usize = 200;

pub fn validate_title(raw: &str) -> Result<String, String> {
    let title = raw.trim();
    if title.is_empty() {
        return Err("Task cannot be empty.".to_string());
    }
    if title.chars().count() > MAX_TITLE_LEN {
        return Err("Task is too long.".to_string());
    }
    Ok(title.to_string())
}
