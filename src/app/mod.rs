//! # Jirati Application Module
//!
//! This module provides the core application logic for interacting with Jira and Git.
//! It handles branch information extraction, Jira issue ID parsing, and provides
//! a unified interface for Jira operations.

use crate::jirati::models::*;
use crate::jirati::Jirati;

use crate::args::Args as Cli;
use clap::Parser;
use regex::Regex;
use std::io::Error;
use std::process::{Command, Output, Stdio};
use colorize::AnsiColor;
use inquire::{Select, Text};
use inquire::error::InquireResult;
use crate::errors::Errors;

/// Represents the type of Git branch in the workflow.
///
/// This enum is used to categorize branches based on their purpose
/// in the development workflow.
#[derive(Debug, PartialEq, Clone)]
pub enum BranchType {
    /// Represents an undefined or unknown branch type
    None,
    /// Feature branch for developing new features
    /// Format: `feature/JIRA-123-description`
    Feature,
    /// Hotfix branch for critical bug fixes in production
    /// Format: `hotfix/JIRA-123-description`
    Hotfix,
    /// Release branch for preparing a new release
    /// Format: `release/1.0.0`
    Release,
    /// Support branch for long-term maintenance of released versions
    /// Format: `support/1.0.x`
    Support
}

impl std::fmt::Display for BranchType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            BranchType::None => "none",
            BranchType::Feature => "feature",
            BranchType::Hotfix => "hotfix",
            BranchType::Release => "release",
            BranchType::Support => "support",
        };
        write!(f, "{}", s)
    }
}

impl From<&str> for BranchType {
    fn from(value: &str) -> Self {
        match value {
            "feature" => BranchType::Feature,
            "hotfix" => BranchType::Hotfix,
            "release" => BranchType::Release,
            "support" => BranchType::Support,
            _ => BranchType::None,
        }
    }
}

/// Main application structure that holds the application state and provides
/// methods to interact with both Git and Jira.
///
/// # Examples
///
/// ```no_run
/// use jirati::app::App;
///
/// let app = App::new();
/// println!("Current branch: {}", app.branch);
/// println!("Issue ID: {}", app.issue_id);
/// ```
#[derive(Debug)]
pub struct App {
    /// Remotes of the current repository
    pub remotes: Vec<String>,
    /// Default remote of the current repository
    pub default_remote: String,
    /// The type of the current Git branch
    pub branch_type: BranchType,
    /// The name of the current Git branch
    pub branch: String,
    /// The Jira issue ID extracted from the branch name (e.g., "PROJ-123")
    /// Defaults to "NOID" if no issue ID is found
    pub issue_id: String,
    /// The Jira client instance for making API requests
    pub jirati: Jirati,
    /// CLI Arguments parser
    pub args: Cli,
    /// AI Message
    pub ai_message: Option<String>,
    /// Last command output
    pub command_output: Option<String>,
}

impl App {
    /// Creates a new instance of the application.
    ///
    /// This will:
    /// 1. Get the current Git branch name
    /// 2. Parse the branch name to determine its type
    /// 3. Extract the Jira issue ID if present
    /// 4. Initialize the Jira client
    ///
    /// # Panics
    ///
    /// Panics if it cannot obtain the current Git branch name.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use jirati::app::App;
    ///
    /// let app = App::new();
    /// println!("Branch type: {}", app.branch_type);
    /// ```
    pub fn new() -> Self {
        // Create a jirati instance
        let mut jirati = Jirati::new();

        // First of all, parse arguments
        let args = Cli::parse();

        // Obtain remotes
        let remotes: Vec<String> = String::from_utf8(
            Self::obtain_remotes().expect("Cannot obtain git remotes from shell.").stdout
        ).unwrap()
            .lines()
            .map(String::from)
            .collect();

        if remotes.is_empty() {
            eprintln!("No remotes found.");
            panic!("No remotes found.");
        } else {
            // Check if already exists a default remote inside .config.json file
            let chosen_remote = jirati.local_config
                .get_default_remote();

            if chosen_remote.is_empty() && remotes.len() > 1 {
                jirati.local_config
                    .set_default_remote(Select::new("There are multiple remotes, please select a default remote:", remotes.clone())
                        .prompt()
                        .unwrap()
                    );
                println!("{}", "Remember that you can specify a different remote by running `jirati --remote=<remote>`.".cyanb());
            }
        }

        // Then, obtain the current branch name
        let branch_name = String::from_utf8(
            Self::obtain_branch().expect("Cannot obtain git branch from shell.").stdout.to_owned()
        ).unwrap()
            .trim()
            .to_string();

        let mut branch_type: BranchType = BranchType::None;
        let mut issue_id = "NOID".to_owned();

        // Regex to obtain ISSUE_ID from branch: /(feature\/|hotfix\/|fix\/)?([A-Z]+-\d+)/gmi
        let regex = Regex::new(r"(feature/|hotfix/|fix/)?([A-Z]+-\d+)");
        let captures = regex.unwrap().captures(branch_name.as_str());

        if let Some(capture) = captures {
            if let Some(branch_type_match) = capture.get(1) {
                let branch_type_str = branch_type_match.as_str();
                // Remove the leading "/" from the branch type.
                let branch_type_str = branch_type_str.replace("/", "");
                // Convert the branch type to BranchType.
                branch_type = BranchType::from(branch_type_str.as_str());
            }
            if let Some(branch) = capture.get(2) {
                issue_id = branch
                    .as_str()
                    .to_string()
                    .trim()
                    .to_string();
            }
        }

        // The app struct is the main struct of the application.
        // It contains the branch name, the issue id and the jirati client.
        App {
            remotes,
            default_remote: jirati.local_config.get_default_remote(),
            branch_type,
            branch: branch_name,
            jirati,
            issue_id,
            args,
            ai_message: None,
            command_output: None,

        }
    }

    fn obtain_remotes() -> Result<Output, Error> {
        Command::new("git")
            .stdout(Stdio::piped())
            .arg("remote")
            .arg("show")
            .output()
    }

    /// Obtains the current git branch name by executing `git branch --show-current`.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the command output if successful,
    /// or an `std::io::Error` if the command fails.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    fn obtain_branch() -> Result<Output, Error> {
        Command::new("git")
            .stdout(Stdio::piped())
            .arg("branch")
            .arg("--show-current")
            .output()
    }


    /// Obtain issue details from Jira for the current issue ID.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the issue details if successful,
    /// or a `JiraError` if the request fails.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Jira API request fails
    /// or if the response cannot be parsed.
    ///
    /// # Examples
    ///
    ///
    pub fn get_issue_details(&self) -> anyhow::Result<JiraIssue> {
        self.jirati.get_issue_details(&self.issue_id)
    }

    /// Obtains the list of staged files by executing `git diff --staged --name-only`.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the command output if successful,
    /// or an `std::io::Error` if the command fails.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub(crate) fn get_staged_files(&self) -> anyhow::Result<Vec<String>> {
        let command_out = Command::new("git")
            .arg("diff")
            .arg("--staged")
            .arg("--name-only")
            .output()
            .unwrap();
        let command_out = String::from_utf8(command_out.stdout).unwrap();
        let command_out = command_out.split_whitespace().collect::<Vec<&str>>();
        let command_out = command_out.iter().map(|s| s.to_string()).collect::<Vec<String>>();

        Ok(command_out)
    }

    /// Obtains the list of unstaged files by executing `git diff --name-only`.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the command output if successful,
    /// or an `std::io::Error` if the command fails.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub(crate) fn get_unstaged_files(&self) -> anyhow::Result<Vec<String>> {
        let command_out = Command::new("git")
            .arg("diff")
            .arg("--name-only")
            .output()
            .unwrap();
        let command_out = String::from_utf8(command_out.stdout).unwrap();
        let command_out = command_out.split_whitespace().collect::<Vec<&str>>();
        let command_out = command_out.iter().map(|s| s.to_string()).collect::<Vec<String>>();

        Ok(command_out)
    }

    /// Add files to the staging area.
    ///
    /// # Arguments
    ///
    /// * `files` - The files to add to the staging area.
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub fn add_files(&mut self, files: InquireResult<Vec<String>>) -> &Self {
        let command_out = Command::new("git")
            .arg("add")
            .args(files.unwrap())
            .output()
            .unwrap();

        let command_out = String::from_utf8(command_out.stdout).unwrap();
        self.command_output = Some(command_out.clone());
        self
    }

    pub fn remove_files(&mut self, files: InquireResult<Vec<String>>) -> &Self {
        let command_out = Command::new("git")
            .arg("restore")
            .arg("--staged")
            .args(files.unwrap())
            .output()
            .unwrap();

        let command_out = String::from_utf8(command_out.stdout).unwrap();
        self.command_output = Some(command_out.clone());
        self
    }

    /// Pull the latest changes from the remote repository for the current branch.
    ///
    /// # Arguments
    ///
    /// * `remote` - The remote repository to pull from. If not specified, defaults to "origin".
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub fn pull(&mut self) -> &Self {
        let command_out = Command::new("git")
            .arg("pull")
            .arg(self.default_remote.clone())
            .arg(&self.branch)
            .output()
            .unwrap();

        let command_out = String::from_utf8(command_out.stdout).unwrap();
        self.command_output = Some(command_out.clone());
        self
    }

    /// Push the current branch to the remote repository.
    ///
    /// # Arguments
    ///
    /// * `remote` - The remote repository to push to. If not specified, defaults to "origin".
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub fn push(&mut self) -> &Self {
        let command_out = Command::new("git")
            .arg("push")
            .arg(self.default_remote.clone())
            .arg(&self.branch)
            .output()
            .unwrap();

        let command_out = String::from_utf8(command_out.stdout).unwrap();
        self.command_output = Some(command_out.clone());
        self
    }

    /// Commit the current changes to the local repository.
    ///
    /// # Arguments
    ///
    /// * `message` - The commit message.
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Git command fails to execute
    /// or if the output cannot be captured.
    pub fn commit(&mut self, message: Option<String>) -> &Self {
        let command_out = Command::new("git")
            .arg("commit")
            .arg("-m")
            // @todo: replace "" with default value from config
            .arg(message.as_deref().unwrap_or(""))
            .output()
            .unwrap();
        let command_out = String::from_utf8(command_out.stdout).unwrap();
        self.command_output = Some(command_out.clone());
        self
    }

    pub fn get_ai_message(&self) -> Result<String, anyhow::Error> {
        if self.ai_message.is_some() {
            Ok(self.ai_message.clone().unwrap())
        } else {
            // Show git diff 
            let git_diff = Command::new("git")
                .arg("diff")
                .arg("--staged")
                .output()
                .unwrap();
            let git_diff = String::from_utf8(git_diff.stdout).unwrap();

            let response = self.jirati.commit_ai(
                &self.branch_type,
                git_diff.as_str(),
            );

            response
                .map(|chat_response| {
                    chat_response
                        .json::<ChatResponse>()
                        .unwrap()
                        .choices
                        .first()
                        .unwrap()
                        .message
                        .content
                        .clone()
                })
                .map_err(|e| Errors::HuggingfaceApiError(e.to_string()).into())
        }
    }

    /// Generates a commit message based on the git diff using the huggingface.co API.
    ///
    /// # Errors
    ///
    /// This function will return an error if the huggingface.co API request fails
    /// or if the response cannot be parsed.
    ///
    /// # Examples
    ///
    ///
    pub fn commit_ai(&mut self, ai_review: bool) -> &Self {
        let mut ai_message = self.get_ai_message();

        match &ai_message {
            Ok(message) => {
                self.ai_message = Some(message.clone());
                let issue = self.get_issue_details().unwrap();
                let issue_title = issue
                    .get_title()
                    .map(|s| s.to_owned())
                    .unwrap();
                let message= format!(
                    "{} {} - {}",
                    self.issue_id,
                    issue_title,
                    message
                );

                if ai_review {
                    let review_message = self.ai_message.clone().unwrap();
                    let review_message = Text::new("AI generated commit message:")
                        .with_initial_value(review_message.as_str())
                        .prompt();
                    ai_message = Ok(review_message.unwrap());
                }

                self.commit(Some(ai_message.unwrap()));
                println!("✅ {}", self.command_output.clone().unwrap());
            }
            Err(error) => {
                eprintln!("❌ Failed to generate commit message.");
                eprintln!("{error}");
            }
        }

        self
    }

    /// Commit the current changes to the local repository with an interactive commit message.
    ///
    /// Prompts the user to enter a commit message, then commits the changes with the given message.
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will panic if the user input cannot be read.
    ///
    /// # Examples
    ///
    ///
    pub fn commit_interactive(&mut self) -> &Self {
        let manual_commit_message = Text::new("Write your commit message here (*):")
            .prompt()
            .expect("Failed to get commit message");

        self.commit(Some(manual_commit_message))
    }

    /// Comment on a Jira issue with the given message.
    ///
    /// # Arguments
    ///
    /// * `message` - The message to comment on the issue.
    ///
    /// # Returns
    ///
    /// Returns a reference to the `App` instance.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Jira API request fails
    /// or if the response cannot be parsed.
    ///
    /// # Examples
    ///
    ///
    pub fn comment_on_issue(&self, message: Option<&String>) -> &Self {
        match self.jirati.comment_on_issue(&self.issue_id, message) {
            Ok(response) => {
                let comment_response = response.json::<CommentResponse>();

                if let Ok(item) = comment_response {
                    println!("✅ Commented on issue: {}/browse/{}?focusedCommentId={}", self.jirati.get_root_url(), self.issue_id, item.id);
                } else {
                    eprintln!("❌ Failed to comment on issue: {}\n", self.issue_id);
                    eprintln!("{comment_response:?}");
                }
            },
            Err(error) => {
                eprintln!("❌ Failed to comment on issue: {}\n", self.issue_id);
                eprintln!("{error}");
            }
        }

        self
    }

    pub fn out(&self) {
        println!("✅ {}", self.command_output.clone().unwrap());
    }
}