use serde::{Serialize, Deserialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct JiraIssue {
    pub id: String,
    pub key: String,
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(default)]
    pub expand: Option<String>,
    pub fields: Fields,
}

/// # JiraIssue
impl JiraIssue {
    /// # get_title
    /// * The `get_title` method returns the issue's title (formerly `summary`).
    /// # Returns
    /// * `&Option<String>` - The issue's title (summary).
    pub fn get_title(&self) -> Option<&String> {
        self.fields.summary.as_ref()
    }

    /// # get_description
    /// * The `get_description` method returns the issue's description.
    /// # Returns
    /// * `&Option<String>` - The issue's description.
    pub fn get_description(&self) -> &Option<String> {
        &self.fields.description
    }

    // /// # get_comments
    // /// * The `get_comments` method returns issue's comments (if exists)
    // /// # Returns
    // /// `Option<&Vec<Comment>>` - The issue's comments.
    // pub fn get_comments(&self) -> Option<&Vec<Comment>> {
    //     if let Some(comment_collection) = &self.fields.comment {
    //         Some(&comment_collection.comments)
    //     } else {
    //         None
    //     }
    // }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Fields {
    // Campi standard
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub created: Option<String>,
    #[serde(default)]
    pub updated: Option<String>,
    #[serde(default)]
    pub resolutiondate: Option<String>,
    #[serde(default)]
    pub duedate: Option<String>,

    // Status e resolution
    #[serde(default)]
    pub status: Option<Status>,
    #[serde(default)]
    pub resolution: Option<Resolution>,
    #[serde(default)]
    pub priority: Option<Priority>,

    // Persone
    #[serde(default)]
    pub assignee: Option<User>,
    #[serde(default)]
    pub reporter: Option<User>,
    #[serde(default)]
    pub creator: Option<User>,

    // Struttura
    #[serde(default)]
    pub project: Option<Project>,
    #[serde(default)]
    pub issuetype: Option<IssueType>,

    // #[serde(default)]
    // pub parent: Option<ParentIssue>,

    // // Collezioni
    // #[serde(default)]
    // pub labels: Vec<String>,
    // #[serde(default)]
    // pub components: Vec<Component>,
    // #[serde(default)]
    // pub fixVersions: Vec<Version>,
    // #[serde(default)]
    // pub versions: Vec<Version>,
    // #[serde(default)]
    // pub attachment: Vec<Attachment>,
    // #[serde(default)]
    // pub subtasks: Vec<SubTask>,
    // #[serde(default)]
    // pub issuelinks: Vec<IssueLink>,

    // // Commenti e worklog (sono oggetti con array dentro)
    // #[serde(default)]
    // pub comment: Option<CommentCollection>,
    // #[serde(default)]
    // pub worklog: Option<WorklogCollection>,

    // // Time tracking
    // #[serde(default)]
    // pub timetracking: Option<TimeTracking>,
    // #[serde(default)]
    // pub timespent: Option<i64>,
    // #[serde(default)]
    // pub timeestimate: Option<i64>,
    // #[serde(default)]
    // pub timeoriginalestimate: Option<i64>,
    // #[serde(default)]
    // pub aggregatetimespent: Option<i64>,
    // #[serde(default)]
    // pub aggregatetimeestimate: Option<i64>,
    // #[serde(default)]
    // pub aggregatetimeoriginalestimate: Option<i64>,

    // // Progress
    // #[serde(default)]
    // pub progress: Option<Progress>,
    // #[serde(default)]
    // pub aggregateprogress: Option<Progress>,
    // #[serde(default)]
    // pub workratio: Option<i32>,

    // // Watchers e votes
    // #[serde(default)]
    // pub watches: Option<Watches>,
    // #[serde(default)]
    // pub votes: Option<Votes>,
    //
    // // Altri campi standard
    // #[serde(default)]
    // pub environment: Option<String>,
    // #[serde(default)]
    // pub security: Option<serde_json::Value>,
    // #[serde(default)]
    // pub lastViewed: Option<String>,
    // #[serde(default)]
    // pub statuscategorychangedate: Option<String>,
    //
    // // Cattura tutti i custom fields e campi extra
    // #[serde(flatten)]
    // pub extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Status {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(rename = "iconUrl", default)]
    pub icon_url: Option<String>,
    #[serde(rename = "statusCategory", default)]
    pub status_category: Option<StatusCategory>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct StatusCategory {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: i32,
    pub key: String,
    #[serde(rename = "colorName")]
    pub color_name: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Resolution {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Priority {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(rename = "iconUrl", default)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct User {
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(rename = "accountId")]
    pub account_id: String,
    #[serde(rename = "emailAddress", default)]
    pub email_address: Option<String>,
    #[serde(rename = "displayName")]
    pub display_name: String,
    pub active: bool,
    #[serde(rename = "timeZone", default)]
    pub time_zone: Option<String>,
    #[serde(rename = "accountType", default)]
    pub account_type: Option<String>,
    #[serde(rename = "avatarUrls", default)]
    pub avatar_urls: Option<AvatarUrls>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AvatarUrls {
    #[serde(rename = "48x48")]
    pub size_48: String,
    #[serde(rename = "32x32")]
    pub size_32: String,
    #[serde(rename = "24x24")]
    pub size_24: String,
    #[serde(rename = "16x16")]
    pub size_16: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Project {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub key: String,
    pub name: String,
    #[serde(rename = "projectTypeKey", default)]
    pub project_type_key: Option<String>,
    #[serde(default)]
    pub simplified: bool,
    #[serde(rename = "avatarUrls", default)]
    pub avatar_urls: Option<AvatarUrls>,
    #[serde(rename = "projectCategory", default)]
    pub project_category: Option<ProjectCategory>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectCategory {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IssueType {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(rename = "iconUrl", default)]
    pub icon_url: Option<String>,
    #[serde(default)]
    pub subtask: bool,
    #[serde(rename = "avatarId", default)]
    pub avatar_id: Option<i64>,
    #[serde(rename = "hierarchyLevel", default)]
    pub hierarchy_level: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ParentIssue {
    pub id: String,
    pub key: String,
    #[serde(rename = "self")]
    pub self_link: String,
    pub fields: ParentIssueFields,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ParentIssueFields {
    pub summary: String,
    pub status: Status,
    pub priority: Priority,
    pub issuetype: IssueType,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Component {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Version {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub released: bool,
    #[serde(rename = "releaseDate", default)]
    pub release_date: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Attachment {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub filename: String,
    pub author: User,
    pub created: String,
    pub size: i64,
    #[serde(rename = "mimeType")]
    pub mime_type: String,
    pub content: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SubTask {
    pub id: String,
    pub key: String,
    #[serde(rename = "self")]
    pub self_link: String,
    pub fields: SubTaskFields,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SubTaskFields {
    pub summary: String,
    pub status: Status,
    pub priority: Priority,
    pub issuetype: IssueType,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IssueLink {
    pub id: String,
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(rename = "type")]
    pub link_type: IssueLinkType,
    #[serde(rename = "outwardIssue", default)]
    pub outward_issue: Option<LinkedIssue>,
    #[serde(rename = "inwardIssue", default)]
    pub inward_issue: Option<LinkedIssue>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IssueLinkType {
    pub id: String,
    pub name: String,
    pub inward: String,
    pub outward: String,
    #[serde(rename = "self")]
    pub self_link: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LinkedIssue {
    pub id: String,
    pub key: String,
    #[serde(rename = "self")]
    pub self_link: String,
    pub fields: LinkedIssueFields,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LinkedIssueFields {
    pub summary: String,
    pub status: Status,
    pub priority: Priority,
    pub issuetype: IssueType,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CommentCollection {
    pub comments: Vec<Comment>,
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(rename = "maxResults")]
    pub max_results: i32,
    pub total: i32,
    #[serde(rename = "startAt")]
    pub start_at: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Comment {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub author: User,
    pub body: String,
    #[serde(rename = "updateAuthor")]
    pub update_author: User,
    pub created: String,
    pub updated: String,
    #[serde(rename = "jsdPublic", default)]
    pub jsd_public: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct WorklogCollection {
    pub worklogs: Vec<Worklog>,
    #[serde(rename = "self", default)]
    pub self_link: Option<String>,
    #[serde(rename = "maxResults")]
    pub max_results: i32,
    pub total: i32,
    #[serde(rename = "startAt")]
    pub start_at: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Worklog {
    #[serde(rename = "self")]
    pub self_link: String,
    pub id: String,
    pub author: User,
    #[serde(rename = "updateAuthor")]
    pub update_author: User,
    #[serde(default)]
    pub comment: Option<String>,
    pub started: String,
    #[serde(rename = "timeSpent")]
    pub time_spent: String,
    #[serde(rename = "timeSpentSeconds")]
    pub time_spent_seconds: i64,
    #[serde(rename = "issueId")]
    pub issue_id: String,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TimeTracking {
    #[serde(rename = "originalEstimate", default)]
    pub original_estimate: Option<String>,
    #[serde(rename = "remainingEstimate", default)]
    pub remaining_estimate: Option<String>,
    #[serde(rename = "timeSpent", default)]
    pub time_spent: Option<String>,
    #[serde(rename = "originalEstimateSeconds", default)]
    pub original_estimate_seconds: Option<i64>,
    #[serde(rename = "remainingEstimateSeconds", default)]
    pub remaining_estimate_seconds: Option<i64>,
    #[serde(rename = "timeSpentSeconds", default)]
    pub time_spent_seconds: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Progress {
    pub progress: i64,
    pub total: i64,
    pub percent: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Watches {
    #[serde(rename = "self")]
    pub self_link: String,
    #[serde(rename = "watchCount")]
    pub watch_count: i32,
    #[serde(rename = "isWatching")]
    pub is_watching: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Votes {
    #[serde(rename = "self")]
    pub self_link: String,
    pub votes: i32,
    #[serde(rename = "hasVoted")]
    pub has_voted: bool,
}

// Request comment structs
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<User>,
    pub body: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<Vec<Property>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rendered_body: Option<String>,
    #[serde(rename = "self")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub self_link: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_author: Option<User>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<Visibility>,
}

#[derive(Debug, Serialize, Deserialize)]
/// Response comment struct.
///
/// This struct contains the response of a comment request from the Jira API.
///
/// # Fields
///
/// * `id` - The ID of the comment.
pub struct CommentResponse {
    pub id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Property {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Visibility {
    #[serde(rename = "type")]
    pub visibility_type: String,
    pub value: String,
}

impl CommentRequest {
    /// Create a new comment request with only the body (the most common case).
    /// # Arguments
    /// * `body` - The body of the comment.
    /// # Returns
    /// * `CommentRequest` - The comment request.
    pub fn new_simple(body: String) -> Self {
        Self {
            author: None,
            body: body.clone(),
            created: None,
            id: None,
            properties: None,
            rendered_body: Some(body),
            self_link: None,
            update_author: None,
            updated: None,
            visibility: None,
        }
    }

    /// Create a new comment request with visibility.
    /// # Arguments
    /// * `body` - The body of the comment.
    /// * `visibility_type` - The visibility type.
    /// * `value` - The visibility value.
    /// # Returns
    /// * `CommentRequest` - The comment request.
    pub fn new_with_visibility(body: String, visibility_type: String, value: String) -> Self {
        Self {
            author: None,
            body,
            created: None,
            id: None,
            properties: None,
            rendered_body: None,
            self_link: None,
            update_author: None,
            updated: None,
            visibility: Some(Visibility {
                visibility_type,
                value,
            }),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub messages: Vec<Message>,
    pub model: String,
    pub stream: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl ChatRequest {
    // Create a new chat request with a single user message.
    pub fn new(model: String, user_message: String) -> Self {
        Self {
            messages: vec![Message {
                role: "user".to_string(),
                content: user_message,
            }],
            model,
            stream: false,
        }
    }

    // Create a new chat request with multiple messages.
    pub fn new_with_messages(model: String, messages: Vec<Message>, stream: bool) -> Self {
        Self {
            messages,
            model,
            stream,
        }
    }

    // Add a new message to the chat request.
    pub fn add_message(&mut self, role: String, content: String) {
        self.messages.push(Message { role, content });
    }
}

impl Message {
    /// Create a new `Message` with the given `role` and `content`.
    ///
    /// # Arguments
    /// * `role` - The role of the message.
    /// * `content` - The content of the message.
    ///
    /// # Returns
    /// * `Message` - The newly created message.
    ///
    /// # Examples
    ///
    ///
    pub fn new(role: &str, content: String) -> Self {
        Self {
            role: role.to_string(),
            content,
        }
    }

    /// Create a new `Message` with the given `content` as the role of "user".
    ///
    /// # Arguments
    /// * `content` - The content of the message.
    ///
    /// # Returns
    /// * `Message` - The newly created message with the role of "user".
    ///
    /// # Examples
    ///
    ///
    pub fn user(content: String) -> Self {
        Self::new("user", content)
    }

    /// Create a new `Message` with the given `content` as the role of "assistant".
    ///
    /// # Arguments
    /// * `content` - The content of the message.
    ///
    /// # Returns
    /// * `Message` - The newly created message with the role of "assistant".
    ///
    /// # Examples
    ///
    pub fn assistant(content: String) -> Self {
        Self::new("assistant", content)
    }


    /// Create a new `Message` with the given `content` as the role of "system".
    ///
    /// # Arguments
    /// * `content` - The content of the message.
    ///
    /// # Returns
    /// * `Message` - The newly created message with the role of "system".
    ///
    /// # Examples
    ///
    pub fn system(content: String) -> Self {
        Self::new("system", content)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub id: String,
    pub created: u64,
    pub choices: Vec<Choice>,
    pub usage: Usage,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub message: ResponseMessage,
    pub finish_reason: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Usage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue_time: Option<f64>,
    pub prompt_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_time: Option<f64>,
    pub completion_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completion_time: Option<f64>,
    pub total_tokens: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_time: Option<f64>,
}