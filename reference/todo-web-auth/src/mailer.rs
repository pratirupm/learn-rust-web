use tracing::info;

pub trait Mailer: Send + Sync {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()>;
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ConsoleMailer;

impl Mailer for ConsoleMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()> {
        info!(to, link, "password reset link");
        Ok(())
    }
}
