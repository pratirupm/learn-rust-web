use std::collections::HashMap;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};

pub fn random_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("randomness");
    URL_SAFE_NO_PAD.encode(bytes)
}

pub fn hash_token(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

#[derive(Debug, Default)]
pub struct Sessions {
    pub rows: HashMap<String, (i64, i64)>,
}

impl Sessions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self, user_id: i64, now: i64, ttl: i64) -> String {
        let token = random_token();
        self.rows
            .insert(hash_token(&token), (user_id, now + ttl));
        token
    }

    pub fn user(&self, token: &str, now: i64) -> Option<i64> {
        self.rows
            .get(&hash_token(token))
            .filter(|(_, expires)| *expires > now)
            .map(|(user, _)| *user)
    }
}
