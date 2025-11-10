mod style;

use style::CARGO_STYLING;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "jirati", version = "1.0", styles = CARGO_STYLING)]
/// Jirati simplify the process of committing to git, using portions (the title) of Jira issues as a
/// part of the commit messages. Also could suggest commit messages using AI, based on the git changes. {n}
/// Examples:
/// - `jirati -a -p -P -j`
///    This will generate an AI commit message, pull the latest changes from the remote repository, push the changes to the remote repository and insert a comment on the Jira issue with the commit id and the commit message.{n}
/// - `jirati -p -P -j -c 'feat: add jirati'`
///    This will create a commit using the provided text, pull the latest changes from the remote repository, push the changes to the remote repository and insert a comment on the Jira issue with the commit id and the commit message.{n}
#[command(verbatim_doc_comment)]
pub struct Args {
    #[arg(short, long, default_value_t = false)]
    /// Generate AI commit message, based on git changes
    pub ai_commit: bool,

    #[arg(long = "rev", default_value_t = false)]
    /// Allow user to review the AI generated commit message before committing it
    pub ai_review: bool,

    #[arg(short, long, default_value_t = false)]
    /// Show the title of the Jira issue
    pub show_title: bool,

    #[arg(short = 'd', long = "desc", default_value_t = false)]
    /// Show the description of the Jira issue
    pub show_description: bool,

    #[arg(short = 'p', long, alias = "get", default_value_t = false)]
    /// Pull the latest changes from the remote repository before committing
    pub pull: bool,

    #[arg(short = 'P', long, alias = "push", default_value_t = false)]
    /// Push the changes to the remote repository after committing
    pub push: bool,

    #[arg(short, long)]
    /// Commit the changes to the local repository. If not specified, commits with the default message.
    /// If -a (AI commit) is specified, commits with the AI generated message, based on the git changes.
    pub commit: Option<String>,

    #[arg(short = 'i', long, default_value_t = false)]
    /// Commit the changes to the local repository with an interactive commit message.
    /// Prompts the user to enter a commit message, then commits the changes with the given message.
    pub interactive_commit: bool,

    #[arg(short = 'j', long, default_value_t = false)]
    /// Insert a comment on the Jira issue with the commit id and the commit message.
    pub comment_on_jira: bool,

    #[arg(short = 'r', long)]
    /// Remote to use for pull and push operations. If not specified, uses the default remote.
    pub remote: Option<String>,

    #[arg(long = "stage")]
    /// Add files to the staging area before committing.
    pub add: bool,

    #[arg(long = "unstage")]
    /// Remove files from the staging area before committing.
    pub remove: bool,
}