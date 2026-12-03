#[derive(Debug, thiserror::Error)]
pub enum IdeError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),
}
