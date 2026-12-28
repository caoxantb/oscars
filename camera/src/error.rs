use thiserror::Error;

#[derive(Debug, Error)]
pub enum CameraError {
    #[error(transparent)]
    Config(#[from] crate::config::ConfigError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("tracing initialization failed: {0}")]
    Tracing(#[from] tracing_subscriber::util::TryInitError),
}
