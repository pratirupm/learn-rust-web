use tracing::{info, warn};

pub trait Mailer: Send + Sync {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ConsoleMailer;

impl Mailer for ConsoleMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()> {
        if cfg!(debug_assertions) {
            info!(to, link, "password reset link (development)");
        } else {
            warn!(
                to,
                "console mailer is development-only; configure a real mailer"
            );
        }
        Ok(())
    }
}
