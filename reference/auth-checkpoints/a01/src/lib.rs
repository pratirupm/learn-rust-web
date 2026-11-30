#[derive(Debug, Clone)]
pub struct User {
    pub id: i64,
    pub email: String,
    pub password_hash: String,
}

#[derive(Debug, Default)]
pub struct Store {
    pub users: Vec<User>,
    next_id: i64,
}

impl Store {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create(&mut self, email: &str, password_hash: &str) -> Result<i64, String> {
        if self.users.iter().any(|user| user.email == email) {
            return Err("Could not create account with those details.".to_string());
        }
        self.next_id += 1;
        self.users.push(User {
            id: self.next_id,
            email: email.to_string(),
            password_hash: password_hash.to_string(),
        });
        Ok(self.next_id)
    }

    pub fn find(&self, email: &str) -> Option<&User> {
        self.users.iter().find(|user| user.email == email)
    }
}
