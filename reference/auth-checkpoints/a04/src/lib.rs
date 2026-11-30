use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

pub trait Mailer {
    fn send_password_reset(&self, to: &str, link: &str) -> String;
}

pub struct ConsoleMailer;

impl Mailer for ConsoleMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> String {
        format!("to={to} link={link}")
    }
}

pub fn hash_token(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

#[derive(Debug)]
pub struct ResetToken {
    pub token_hash: String,
    pub user_id: i64,
    pub expires_at: i64,
    pub used: bool,
}

pub fn create_reset(user_id: i64, now: i64, ttl: i64) -> (String, ResetToken) {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("randomness");
    let token = URL_SAFE_NO_PAD.encode(bytes);
    (
        token.clone(),
        ResetToken {
            token_hash: hash_token(&token),
            user_id,
            expires_at: now + ttl,
            used: false,
        },
    )
}

pub fn redeem(reset: &mut ResetToken, token: &str, now: i64) -> Option<i64> {
    if reset.used || now >= reset.expires_at || reset.token_hash != hash_token(token) {
        return None;
    }
    reset.used = true;
    Some(reset.user_id)
}
