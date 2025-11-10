use std::process::Command;
use anyhow::Context;
use crate::app::App;

mod jirati;
mod app;
mod args;
mod config;
mod errors;

// @TODO:
//        - Embed a first time run wizard to guide the user through the setup process.

/// Main entry point of the application.
///
fn main() {
    let mut app = App::new();
    let issue = app.get_issue_details().context("Failed to get issue details").unwrap();

    // Check if remote is set
    if app.args.remote.is_some() {
        app.default_remote = app.args.remote.clone().unwrap();
    }

    if app.args.add {
        let unstaged_files = app.get_unstaged_files().unwrap();
        let files_to_add = inquire::MultiSelect::new("Select files to add in stage:", unstaged_files)
            .prompt();
        app.add_files(files_to_add);
    }

    if app.args.remove {
        let staged_files = app.get_staged_files().unwrap();

        let files_to_remove = inquire::MultiSelect::new("Select files to remove from stage:", staged_files)
            .prompt();
        app.remove_files(files_to_remove);
    }


    // If `git diff --staged` is empty means there are no changes to commit.
    let diff = Command::new("git")
        .arg("diff")
        .arg("--staged")
        .output()
        .unwrap();
    let diff = String::from_utf8(diff.stdout).unwrap();
    if diff.is_empty() {
        let unstaged_files = app.get_unstaged_files().unwrap();

        // Ask user to select files to add in stage.
        let files_to_add = inquire::MultiSelect::new("Select files to add in stage:", unstaged_files)
            .prompt();
        app.add_files(files_to_add);
    }

    // First of all, commit things before losing them.
    if app.args.commit.is_some() && !app.args.ai_commit {
        // Check if -i (interactive commit message) is set.
        if app.args.interactive_commit {
            app.commit_interactive();
        } else {
            app.commit(app.args.commit.clone()).out();
        }
    } else if app.args.ai_commit {
        app.commit_ai(app.args.ai_review);
    }

    // If the user wants to  pull and push, do both.
    if app.args.pull && app.args.push {
        app.pull().out();
        app.push().out();
    } else if app.args.pull {
        app.pull().out();
    } else if app.args.push {
        app.push().out();
    }

    // Check if the user wants to show the title of the issue.
    if app.args.show_title {
        println!("{}", issue.get_title().unwrap());
    }

    // Check if the user wants to show the description of the issue.
    if app.args.show_description {
        println!("{}", issue.get_description().clone().unwrap());
    }

    // Lastly check if the user wants to comment on the issue.
    if app.args.comment_on_jira {
        if app.args.commit.is_some() {
            app.comment_on_issue(Some(&app.args.commit.clone().unwrap()));
        } else if app.args.ai_commit {
            let ai_message = app.get_ai_message();
            if let Ok(ai_message) = ai_message {
                app.comment_on_issue(Some(&ai_message));
            } else {
                eprintln!("Failed to generate commit message.");
                eprintln!("{}", ai_message.err().unwrap());
            }
        }
    }
}