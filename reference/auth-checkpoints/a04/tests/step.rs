use auth_a04::Mailer;

#[test]
fn reset_tokens_are_single_use_and_checked() {
    let (token, mut reset) = auth_a04::create_reset(9, 100, 60);
    assert_eq!(auth_a04::redeem(&mut reset, &token, 120), Some(9));
    assert_eq!(auth_a04::redeem(&mut reset, &token, 130), None);

    let (token, mut reset) = auth_a04::create_reset(9, 100, 60);
    assert_eq!(auth_a04::redeem(&mut reset, &token, 200), None);

    let (_token, reset) = auth_a04::create_reset(9, 100, 60);
    let mailer = auth_a04::ConsoleMailer;
    assert!(mailer
        .send_password_reset("ada@example.com", "http://localhost/reset/abc")
        .contains("ada@example.com"));
    assert!(!reset.used);
}
