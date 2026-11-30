pub fn add(left: i64, right: i64) -> i64 {
    left + right
}

pub fn classify(number: i64) -> &'static str {
    if number < 0 {
        "negative"
    } else if number == 0 {
        "zero"
    } else {
        "positive"
    }
}
