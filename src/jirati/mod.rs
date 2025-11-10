pub mod models;

use crate::app::BranchType;
use crate::config::Config;
use crate::errors::Errors;
use crate::jirati::models::{ChatRequest, CommentRequest, JiraIssue};
use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use dotenv::dotenv;
use reqwest::blocking::{Client, Response};
use std::env;
/* @TODO: Features to implement:
 *        - More detailed error handling.
 */

/// Module for interacting with the Jira API.
///
/// `BASE_URL` Jira API base URL.
const BASE_URL: &str = "https://{}.atlassian.net/rest/api/2";

/// Environment variable names required for Jira API interaction.
const CONFIG_ENV_NAMES: [&str; 3] = ["JIRATI_USER", "JIRATI_TOKEN", "JIRATI_DOMAIN"];

/// Struct to hold Jira authentication details.
#[derive(Debug)]
pub struct JiratiAuth {
    pub user: String,
    pub token: String,
    pub domain: String,
}

/// `Jirati` struct to interact with Jira API.
#[derive(Debug)]
pub struct Jirati {
    pub local_config: Config,
    /// Config
    config: JiratiAuth,
    /// Reqwest (blocking) client.
    client: Client
}

impl Jirati {
    /// Create a new `Jirati` instance.
    pub fn new() -> Self {
        dotenv().ok();

        // Load missing environment variables.
        let mut missing_vars = Vec::new();
        for &var in &CONFIG_ENV_NAMES {
            if env::var(var).is_err() {
                missing_vars.push(var);
            }
        }

        // If not empty means that someone of the required environment variable is missing.
        if !missing_vars.is_empty() {
            panic!("Missing environment variables: {:?}", missing_vars);
        }

        // We are using the const CONFIG_ENV_NAMES ([&str; 3] array) mainly to avoid typos.
        Jirati {
            config: JiratiAuth {
                user: env::var(CONFIG_ENV_NAMES[0]).unwrap(),
                token: env::var(CONFIG_ENV_NAMES[1]).unwrap(),
                domain: env::var(CONFIG_ENV_NAMES[2]).unwrap(),
            },
            local_config: Config::new(),
            client: Client::new(),
        }
    }

    /// Returns the root URL of the Jira instance.
    ///
    /// # Returns
    ///
    /// * `String` - The root URL of the Jira instance.
    ///
    /// # Examples
    ///
    ///
    pub fn get_root_url(&self) -> String {
        format!("https://{}.atlassian.net", self.config.domain)
    }

    /// Generate Authorization header for request authentication through Basic Auth.
    /// # Returns
    /// * `(String, String)` - The header name and value.
    pub fn get_auth_header(&self) -> (String, String) {
        let auth_value = "Basic ".to_owned() + &STANDARD.encode(format!("{}:{}", self.config.user, self.config.token));

        ("Authorization".to_string(), auth_value)
    }

    /// Get the base URL for the Jira API request.
    ///
    /// # Returns
    ///
    /// * `String` - The base URL for the Jira API request.
    ///
    fn get_base_url(&self) -> String {
        BASE_URL.replace("{}", &self.config.domain)
    }

    /// Base GET request to Jira API.
    /// # Arguments
    /// * `endpoint` - The Jira API endpoint to call.
    /// # Returns
    /// * `Result<String, errors::JiraError>` - The response body or an error.
    fn get(&self, endpoint: &str) -> Result<Response> {
        let base_url = self.get_base_url();
        let auth = &self.get_auth_header();

        let response = self.client.get(format!("{}/{endpoint}", base_url))
            .header(&auth.0, &auth.1)
            .send();

        match response {
            // Err(e) => Err(JiraError {
            //     code: 500,
            //     message: format!("Error: Failed to send request - {}", e),
            //     ..JiraError::default()
            // }),
            Err(e) => Err(Errors::JiraApiError(e.to_string()).into()),
            // Return the raw response for further processing.
            Ok(resp) => Ok(resp),
        }
    }


    /// Obtain issue details from Jira.
    /// # Arguments
    /// * `issue_id` - The ID of the Jira issue to retrieve.
    /// # Returns
    /// * `Result<JiraIssue>` - The issue details or an error.
    pub fn get_issue_details(&self, issue_id: &str) -> anyhow::Result<JiraIssue> {
        let endpoint = format!("issue/{}", issue_id);

        // let debug_txt: Result<String, anyhow::Error> = self.get(&endpoint).unwrap()
        //     .text()
        //     .map_err(|e| Errors::JiraApiError(e.to_string()).into());
        //
        // let deb = debug_txt.is_ok();

        self.get(&endpoint)?
            .json()
            .context("Failed to parse response")
            .map_err(|e| Errors::JiraApiError(e.to_string()).into())
    }

    pub fn get_issue_details_dbg(&self, issue_id: &str) {
        let endpoint = format!("issue/{issue_id}");
        let response: Result<String, anyhow::Error> = self.get(&endpoint).unwrap()
            .text()
            .map_err(|e| Errors::JiraApiError(e.to_string()).into());
        // DEBUG
        println!("Response JSON: {}", response.unwrap());
    }


    /// Comment on a Jira issue.
    ///
    /// # Arguments
    ///
    /// * `issue_id` - The ID of the Jira issue to comment on.
    /// * `message` - The comment message to post.
    ///
    /// # Returns
    ///
    /// * `Result<Response, JiraError>` - The comment post result or an error.
    ///
    /// # Errors
    ///
    /// This function will return an error if the Jira API request fails
    /// or if the response cannot be parsed.
    ///
    pub fn comment_on_issue(&self, issue_id: &str, message: Option<&String>) -> Result<Response> {
        let base_url = &self.get_base_url();
        let endpoint = format!("issue/{issue_id}/comment");
        let auth = &self.get_auth_header();

        let mut default_message = format!("Pushed changes for the {issue_id} issue.");

        // @todo: replace the "unwrap_or" message with default one set in the config file.
        if message.is_some_and(|msg| { !msg.is_empty() }) {
            default_message = format!("{default_message}\n {{code}}\n{}\n{{code}}", message.unwrap());
        }
        let comment = CommentRequest::new_simple(default_message.clone());

        self.client.post(format!("{}/{endpoint}", base_url))
            .header(&auth.0, &auth.1)
            .json(&comment)
            .send()
            .map_err(|e| Errors::JiraApiError(e.to_string()).into())
    }


    /// Generates a commit message based on the git diff using the huggingface.co API.
    ///
    /// # Arguments
    ///
    /// * `git_diff` - The git diff to generate a commit message from.
    ///
    /// # Returns
    ///
    /// * `Result<Response, JiraError>` - The commit post result or an error.
    ///
    /// # Errors
    ///
    /// This function will return an error if the huggingface.co API request fails
    /// or if the response cannot be parsed.
    pub fn commit_ai(&self, branch_type: &BranchType, git_diff: &str) -> Result<Response> {
        // @todo: replace prompt string with default value from config
        //        to garantee, to the user, the possibility to change the behavior
        //        of the AI commit message generator. Keep the {git_diff} placeholder
        //        to garantee the same behavior as before.

        // // For only debug purposes
        // let git_diff = "diff --git a/diff_test.txt b/diff_test.txt
        //     index 6b0c6cf..b37e70a 100644
        //     --- a/diff_test.txt
        //     +++ b/diff_test.txt
        //     @@ -1 +1 @@
        //     -this is a git diff test example
        //     +this is a diff example
        // ";

        let prompt = format!("
            Generates a commit message based on the git diff.
            Branch type (in gitflow workflow): {};
            Don't include \"**Commit Message**\" header in the response, only the commit message and (feat) or other branch types prefix.
            Git diff:
            {}
        ", branch_type, git_diff);

        let chat_request = &mut ChatRequest::new(
            // @todo: replace "openai/gpt-oss-120b:cerebras" with default value from config
            "openai/gpt-oss-120b:groq".to_string(),
            prompt
        );

        // Use huggingface.co API to generate an AI summary of the changes. Use the git diff as input.
        let chat_response = self.client.post("https://router.huggingface.co/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.local_config.get_huggingface_api_key()))
            .header("Content-Type", "application/json")
            .json(chat_request)
            .send();

        chat_response
            .map_err(|e| Errors::HuggingfaceApiError(e.to_string()).into())
    }
}
