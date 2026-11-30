#[test]
fn login_is_rate_limited_and_headers_are_set() {
    let limiter = auth_a07::RateLimiter::new();
    for _ in 0..5 {
        assert!(!limiter.is_limited("ada@example.com"));
        limiter.record("ada@example.com");
    }
    assert!(limiter.is_limited("ada@example.com"));
    assert!(!limiter.is_limited("other@example.com"));

    let headers = auth_a07::headers();
    assert!(headers.iter().any(|(name, _)| *name == "content-security-policy"));
    assert!(headers.iter().any(|(_, value)| *value == "nosniff"));
}
