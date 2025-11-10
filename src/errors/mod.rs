use thiserror::Error;

#[derive(Error, Debug)]
pub enum Errors {
    #[error("Jira API Error: {0}")]
    JiraApiError(String),
    #[error("Jira Ticket not found: {0}")]
    JiraTicket404(String),
    #[error("Huggingface API Error: {0}")]
    HuggingfaceApiError(String),
    #[error("Git Error: {0}")]
    GitError(String),
    #[error("There aren't any changes to commit")]
    NoChangesToCommit,
    #[error("Missing configuration: {0}")]
    MissingConfiguration(String),
    #[error("Unknown Error: {0}")]
    UnknownError(String),
}
