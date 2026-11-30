pub mod auth;
pub mod db;
pub mod domain;
pub mod error;
pub mod mailer;
pub mod rate_limit;
pub mod web;

pub use mailer::{ConsoleMailer, Mailer};
pub use web::{Config, router as app, router_with as app_with};
