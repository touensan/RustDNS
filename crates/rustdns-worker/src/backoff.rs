pub const ERROR_LIMIT: usize = 500;

pub fn standard_backoff(attempt: i32) -> i64 {
    (10_i64 << attempt.saturating_sub(1).clamp(0, 6)).min(900)
}

pub fn expire_backoff(attempt: i32) -> i64 {
    match attempt {
        ..=1 => 60,
        2..=4 => 300,
        _ => 3600,
    }
}

pub fn truncate_error(msg: &str, max_chars: usize) -> String {
    msg.chars().take(max_chars).collect()
}
