#!/usr/bin/env bun
/**
 * Build the behavior-checkpoint crates for the First Rust and accounts/security
 * chapters. Each crate carries the code for one chapter and one test. The
 * checkpoints runner copies that test into the previous crate and requires a
 * failure.
 */
import { cp, mkdir, rm, writeFile } from 'node:fs/promises';
import { dirname, join } from 'node:path';

const root = process.cwd();
const out = join(root, 'reference');

type Step = {
	label: string;
	pkg: string;
	lib: string;
	test: string;
	deps?: string[];
	devDeps?: string[];
};

const foundation: Step[] = [
	{
		label: 'f01',
		pkg: 'foundation-01',
		lib: `pub fn greeting() -> &'static str {
    "Hello, Rust"
}
`,
		test: `#[test]
fn greeting_is_printed() {
    assert_eq!(__CRATE__::greeting(), "Hello, Rust");
}
`,
	},
	{
		label: 'f02',
		pkg: 'foundation-02',
		lib: `pub fn add(left: i64, right: i64) -> i64 {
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
`,
		test: `#[test]
fn functions_return_values() {
    assert_eq!(__CRATE__::add(2, 3), 5);
    assert_eq!(__CRATE__::classify(0), "zero");
    assert_eq!(__CRATE__::classify(-1), "negative");
}
`,
	},
	{
		label: 'f03',
		pkg: 'foundation-03',
		lib: `pub fn take(text: String) -> usize {
    text.len()
}

pub fn borrow_len(text: &str) -> usize {
    text.len()
}
`,
		test: `#[test]
fn ownership_moves_and_borrows() {
    let text = String::from("Ada");
    assert_eq!(__CRATE__::take(text), 3);

    let text = String::from("Ada");
    assert_eq!(__CRATE__::borrow_len(&text), 3);
    assert_eq!(text, "Ada");
}
`,
	},
	{
		label: 'f04',
		pkg: 'foundation-04',
		lib: `pub fn length(text: &str) -> usize {
    text.len()
}

pub fn push_item(items: &mut Vec<String>, item: &str) {
    items.push(item.to_string());
}
`,
		test: `#[test]
fn borrows_read_and_write() {
    let text = String::from("hello");
    assert_eq!(__CRATE__::length(&text), 5);

    let mut items = Vec::new();
    __CRATE__::push_item(&mut items, "milk");
    assert_eq!(items, vec!["milk".to_string()]);
}
`,
	},
	{
		label: 'f05',
		pkg: 'foundation-05',
		lib: `#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    All,
    Active,
    Done,
}

impl Filter {
    pub fn matches(self, task: &Task) -> bool {
        match self {
            Self::All => true,
            Self::Active => !task.done,
            Self::Done => task.done,
        }
    }
}
`,
		test: `fn task(title: &str, done: bool) -> __CRATE__::Task {
    __CRATE__::Task {
        title: title.to_string(),
        done,
    }
}

#[test]
fn filter_matches_open_and_done() {
    assert!(__CRATE__::Filter::Active.matches(&task("milk", false)));
    assert!(!__CRATE__::Filter::Active.matches(&task("milk", true)));
    assert!(__CRATE__::Filter::Done.matches(&task("milk", true)));
}
`,
	},
	{
		label: 'f06',
		pkg: 'foundation-06',
		lib: `pub const MAX_TITLE_LEN: usize = 200;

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
`,
		test: `#[test]
fn titles_are_validated() {
    assert_eq!(__CRATE__::validate_title("  milk  ").unwrap(), "milk");
    assert_eq!(
        __CRATE__::validate_title("   ").unwrap_err(),
        "Task cannot be empty."
    );
    assert!(__CRATE__::validate_title(&"x".repeat(201)).is_err());
}
`,
	},
	{
		label: 'f07',
		pkg: 'foundation-07',
		lib: `#[derive(Debug, Clone)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

pub fn open_titles(tasks: &[Task]) -> Vec<String> {
    tasks
        .iter()
        .filter(|task| !task.done)
        .map(|task| task.title.clone())
        .collect()
}

pub fn done_count(tasks: &[Task]) -> usize {
    tasks.iter().filter(|task| task.done).count()
}
`,
		test: `fn task(title: &str, done: bool) -> __CRATE__::Task {
    __CRATE__::Task {
        title: title.to_string(),
        done,
    }
}

#[test]
fn iterators_filter_and_count() {
    let tasks = vec![task("milk", false), task("rust", true), task("ship", false)];
    assert_eq!(
        __CRATE__::open_titles(&tasks),
        vec!["milk".to_string(), "ship".to_string()]
    );
    assert_eq!(__CRATE__::done_count(&tasks), 1);
}
`,
	},
	{
		label: 'f08',
		pkg: 'foundation-08',
		// f09's probe uses #[tokio::test]; this is a test-only dependency.
		devDeps: ['tokio = { version = "1.54.1", features = ["full"] }'],
		lib: `pub struct Task {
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
`,
		test: `use __CRATE__::{Summary, Task};

#[test]
fn traits_share_behavior() {
    let task = Task {
        title: "milk".to_string(),
        done: false,
    };
    assert_eq!(task.summary(), "open: milk");
}
`,
	},
	{
		label: 'f09',
		pkg: 'foundation-09',
		lib: `use std::time::Duration;

pub async fn add_later(left: i64, right: i64) -> i64 {
    tokio::time::sleep(Duration::from_millis(10)).await;
    left + right
}
`,
		test: `#[tokio::test]
async fn async_functions_are_awaited() {
    assert_eq!(__CRATE__::add_later(2, 3).await, 5);
}
`,
		deps: ['tokio = { version = "1.54.1", features = ["full"] }'],
	},
];

const auth: Step[] = [
	{
		label: 'a01',
		pkg: 'auth-01',
		lib: `#[derive(Debug, Clone)]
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
`,
		test: `#[test]
fn accounts_need_unique_emails() {
    let mut store = __CRATE__::Store::new();
    let id = store.create("ada@example.com", "hash").unwrap();
    assert_eq!(id, 1);
    assert!(store.create("ada@example.com", "other").is_err());
    assert_eq!(store.users.len(), 1);
}
`,
	},
	{
		label: 'a02',
		pkg: 'auth-02',
		lib: `use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};

pub fn validate_password(password: &str) -> Result<(), String> {
    let length = password.chars().count();
    if length < 12 {
        return Err("Password must be at least 12 characters.".to_string());
    }
    if length > 128 {
        return Err("Password must be at most 128 characters.".to_string());
    }
    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, String> {
    let mut salt_bytes = [0u8; 16];
    getrandom::fill(&mut salt_bytes).map_err(|error| error.to_string())?;
    let salt = SaltString::encode_b64(&salt_bytes).map_err(|error| error.to_string())?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| error.to_string())
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}
`,
		test: `#[test]
fn passwords_are_hashed_and_verified() {
    assert!(__CRATE__::validate_password("short").is_err());
    let hash = __CRATE__::hash_password("correct horse battery staple").unwrap();
    assert!(hash.starts_with("$argon2"));
    assert!(__CRATE__::verify_password("correct horse battery staple", &hash));
    assert!(!__CRATE__::verify_password("wrong password", &hash));
}
`,
		deps: ['argon2 = "0.5.3"', 'getrandom = "0.3.4"'],
	},
	{
		label: 'a03',
		pkg: 'auth-03',
		lib: `use std::collections::HashMap;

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
`,
		test: `#[test]
fn sessions_expire_and_are_not_stored_raw() {
    let mut sessions = __CRATE__::Sessions::new();
    let token = sessions.create(7, 100, 60);
    assert!(!sessions.rows.contains_key(&token));
    assert_eq!(sessions.user(&token, 120), Some(7));
    assert_eq!(sessions.user(&token, 200), None);
}
`,
		deps: ['base64 = "0.22.1"', 'getrandom = "0.3.4"', 'sha2 = "0.10.9"'],
	},
	{
		label: 'a04',
		pkg: 'auth-04',
		lib: `use base64::Engine;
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
`,
		test: `use __CRATE__::Mailer;

#[test]
fn reset_tokens_are_single_use_and_checked() {
    let (token, mut reset) = __CRATE__::create_reset(9, 100, 60);
    assert_eq!(__CRATE__::redeem(&mut reset, &token, 120), Some(9));
    assert_eq!(__CRATE__::redeem(&mut reset, &token, 130), None);

    let (token, mut reset) = __CRATE__::create_reset(9, 100, 60);
    assert_eq!(__CRATE__::redeem(&mut reset, &token, 200), None);

    let (_token, reset) = __CRATE__::create_reset(9, 100, 60);
    let mailer = __CRATE__::ConsoleMailer;
    assert!(mailer
        .send_password_reset("ada@example.com", "http://localhost/reset/abc")
        .contains("ada@example.com"));
    assert!(!reset.used);
}
`,
		deps: ['base64 = "0.22.1"', 'getrandom = "0.3.4"', 'sha2 = "0.10.9"'],
	},
	{
		label: 'a05',
		pkg: 'auth-05',
		lib: `#[derive(Debug, Clone)]
pub struct Todo {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub done: bool,
}

pub fn toggle(todos: &mut [Todo], user_id: i64, id: i64) -> bool {
    let Some(todo) = todos
        .iter_mut()
        .find(|todo| todo.id == id && todo.user_id == user_id)
    else {
        return false;
    };
    todo.done = !todo.done;
    true
}
`,
		test: `fn todo(id: i64, user_id: i64) -> __CRATE__::Todo {
    __CRATE__::Todo {
        id,
        user_id,
        title: "task".to_string(),
        done: false,
    }
}

#[test]
fn one_user_cannot_toggle_another_users_todo() {
    let mut todos = vec![todo(1, 1), todo(2, 2)];
    assert!(__CRATE__::toggle(&mut todos, 1, 1));
    assert!(!__CRATE__::toggle(&mut todos, 1, 2));
    assert!(!todos[1].done);
}
`,
	},
	{
		label: 'a06',
		pkg: 'auth-06',
		lib: `use subtle::ConstantTimeEq;

pub fn csrf_ok(cookie: Option<&str>, submitted: &str) -> bool {
    let Some(cookie) = cookie else {
        return false;
    };
    cookie.as_bytes().ct_eq(submitted.as_bytes()).into()
}
`,
		test: `#[test]
fn csrf_needs_a_matching_cookie() {
    assert!(__CRATE__::csrf_ok(Some("abc"), "abc"));
    assert!(!__CRATE__::csrf_ok(Some("abc"), "abd"));
    assert!(!__CRATE__::csrf_ok(None, "abc"));
}
`,
		deps: ['subtle = "2.6.1"'],
	},
	{
		label: 'a07',
		pkg: 'auth-07',
		lib: `use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    attempts: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            attempts: Mutex::new(HashMap::new()),
        }
    }

    pub fn is_limited(&self, key: &str) -> bool {
        let mut map = self.attempts.lock().unwrap();
        let recent = map.entry(key.to_string()).or_default();
        recent.retain(|at| *at > Instant::now() - Duration::from_secs(900));
        recent.len() >= 5
    }

    pub fn record(&self, key: &str) {
        let mut map = self.attempts.lock().unwrap();
        map.entry(key.to_string())
            .or_default()
            .push(Instant::now());
    }
}

pub const CSP: &str = "default-src 'self'; frame-ancestors 'none'";

pub fn headers() -> [(&'static str, &'static str); 3] {
    [
        ("content-security-policy", CSP),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "no-referrer"),
    ]
}
`,
		test: `#[test]
fn login_is_rate_limited_and_headers_are_set() {
    let limiter = __CRATE__::RateLimiter::new();
    for _ in 0..5 {
        assert!(!limiter.is_limited("ada@example.com"));
        limiter.record("ada@example.com");
    }
    assert!(limiter.is_limited("ada@example.com"));
    assert!(!limiter.is_limited("other@example.com"));

    let headers = __CRATE__::headers();
    assert!(headers.iter().any(|(name, _)| *name == "content-security-policy"));
    assert!(headers.iter().any(|(_, value)| *value == "nosniff"));
}
`,
	},
];

async function write(path: string, content: string) {
	await mkdir(dirname(path), { recursive: true });
	await writeFile(path, content);
}

async function writeCrate(base: string, step: Step, crateName: string) {
	const dir = join(out, base, step.label);
	const deps = step.deps?.length
		? `\n[dependencies]\n${step.deps.join('\n')}\n`
		: '\n';
	const dev = step.devDeps?.length
		? `\n[dev-dependencies]\n${step.devDeps.join('\n')}\n`
		: '';
	await write(
		join(dir, 'Cargo.toml'),
		`[package]
name = "${step.pkg}"
version = "0.1.0"
edition = "2024"

[lib]
name = "${crateName}"
${deps}${dev}`,
	);
	await write(join(dir, '.gitignore'), '/target\n');
	await write(join(dir, 'src/lib.rs'), step.lib);
	await write(
		join(dir, 'tests/step.rs'),
		step.test.replaceAll('__CRATE__', crateName),
	);
	await write(join(dir, 'tests/probe_template.rs.in'), step.test);
}

async function main() {
	await rm(join(out, 'foundation-checkpoints'), { recursive: true, force: true });
	await rm(join(out, 'auth-checkpoints'), { recursive: true, force: true });

	// Empty crate for the first probe.
	for (const [base, prefix] of [
		['foundation-checkpoints', 'f'],
		['auth-checkpoints', 'a'],
	]) {
		const dir = join(out, base, `${prefix}00`);
		await write(
			join(dir, 'Cargo.toml'),
			`[package]
name = "${base}-00"
version = "0.1.0"
edition = "2024"

[lib]
name = "${base.replaceAll('-', '_')}_00"
`,
		);
		await write(join(dir, '.gitignore'), '/target\n');
		await write(join(dir, 'src/lib.rs'), 'pub fn placeholder() {}\n');
	}

	for (const step of foundation) {
		await writeCrate(
			'foundation-checkpoints',
			step,
			`foundation_${step.label}`,
		);
	}
	for (const step of auth) {
		await writeCrate('auth-checkpoints', step, `auth_${step.label}`);
	}

	// The ship checkpoint is the real authenticated app.
	const final = join(out, 'auth-checkpoints', 'a08');
	await cp(join(root, 'reference/todo-web-auth'), final, {
		recursive: true,
		filter: (source) =>
			!source.includes('/target') &&
			!source.includes('/.git') &&
			!source.endsWith('todos.db') &&
			!source.endsWith('todos.db-wal') &&
			!source.endsWith('todos.db-shm'),
	});

	console.log('Foundation and auth checkpoints built.');
}

await main();
