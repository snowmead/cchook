//! Type-safe parameter extraction for tool events
//!
//! Provides traits and implementations for extracting typed parameters
//! from tool events.

use crate::error::Error;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Trait for extracting parameters from JSON values
pub trait ExtractParams: Sized {
    /// Extract parameters from a JSON value
    fn extract_from(params: &serde_json::Value) -> Result<Self, Error>;
}

/// Generic implementation for any deserializable type
impl<T: DeserializeOwned> ExtractParams for T {
    fn extract_from(params: &serde_json::Value) -> Result<Self, Error> {
        serde_json::from_value(params.clone())
            .map_err(|e| Error::InvalidParameters(format!("Failed to parse parameters: {}", e)))
    }
}

// Common parameter types for Claude Code tools

/// Bash tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BashParams {
    /// The command to execute
    pub command: String,
    /// Command description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Timeout in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
}

/// Edit tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditParams {
    /// File path to edit
    pub file_path: String,
    /// String to replace
    pub old_string: String,
    /// Replacement string
    pub new_string: String,
    /// Replace all occurrences
    #[serde(default)]
    pub replace_all: bool,
}

/// MultiEdit tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiEditParams {
    /// File path to edit
    pub file_path: String,
    /// List of edits to apply
    pub edits: Vec<EditOperation>,
}

/// Single edit operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditOperation {
    /// String to replace
    pub old_string: String,
    /// Replacement string
    pub new_string: String,
    /// Replace all occurrences
    #[serde(default)]
    pub replace_all: bool,
}

/// Read tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadParams {
    /// File path to read
    pub file_path: String,
    /// Line offset
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    /// Number of lines to read
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

/// Write tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteParams {
    /// File path to write
    pub file_path: String,
    /// Content to write
    pub content: String,
}

/// WebFetch tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebFetchParams {
    /// URL to fetch
    pub url: String,
    /// Prompt for content extraction
    pub prompt: String,
}

/// WebSearch tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSearchParams {
    /// Search query
    pub query: String,
    /// Allowed domains
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_domains: Option<Vec<String>>,
    /// Blocked domains
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_domains: Option<Vec<String>>,
}

/// Grep tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrepParams {
    /// Search pattern
    pub pattern: String,
    /// Path to search in
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// File type filter
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub file_type: Option<String>,
    /// Glob pattern filter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glob: Option<String>,
    /// Case insensitive search
    #[serde(rename = "-i", default)]
    pub case_insensitive: bool,
    /// Output mode
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_mode: Option<String>,
    /// Number of lines to show after each match
    #[serde(rename = "-A", skip_serializing_if = "Option::is_none")]
    pub after_context: Option<u32>,
    /// Number of lines to show before each match
    #[serde(rename = "-B", skip_serializing_if = "Option::is_none")]
    pub before_context: Option<u32>,
    /// Number of lines to show before and after each match
    #[serde(rename = "-C", skip_serializing_if = "Option::is_none")]
    pub context: Option<u32>,
    /// Show line numbers in output
    #[serde(rename = "-n", default)]
    pub line_numbers: bool,
    /// Limit output to first N lines/entries
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_limit: Option<u32>,
    /// Enable multiline mode
    #[serde(default)]
    pub multiline: bool,
}

/// Glob tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobParams {
    /// Glob pattern
    pub pattern: String,
    /// Base path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// Task tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskParams {
    /// Task description
    pub description: String,
    /// Task prompt
    pub prompt: String,
}

/// LS tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LSParams {
    /// The absolute path to the directory to list
    pub path: String,
    /// List of glob patterns to ignore
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<String>>,
}

/// TodoWrite tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoWriteParams {
    /// The updated todo list
    pub todos: Vec<TodoItem>,
}

/// Single todo item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    /// Todo content
    pub content: String,
    /// Todo status
    pub status: TodoStatus,
    /// Todo priority
    pub priority: TodoPriority,
    /// Todo ID
    pub id: String,
}

/// Todo status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    Pending,
    InProgress,
    Completed,
}

/// Todo priority
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TodoPriority {
    High,
    Medium,
    Low,
}

/// NotebookRead tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotebookReadParams {
    /// The absolute path to the Jupyter notebook file
    pub notebook_path: String,
    /// The ID of a specific cell to read
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
}

/// NotebookEdit tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotebookEditParams {
    /// The absolute path to the Jupyter notebook file
    pub notebook_path: String,
    /// The new source for the cell
    pub new_source: String,
    /// The ID of the cell to edit
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_id: Option<String>,
    /// The type of the cell
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_type: Option<CellType>,
    /// The type of edit to make
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit_mode: Option<EditMode>,
}

/// Notebook cell type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CellType {
    Code,
    Markdown,
}

/// Notebook edit mode
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EditMode {
    Replace,
    Insert,
    Delete,
}

/// exit_plan_mode tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExitPlanModeParams {
    /// The plan that was created
    pub plan: String,
}

/// MCP IDE getDiagnostics tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPGetDiagnosticsParams {
    /// Optional file URI to get diagnostics for
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<String>,
}

/// MCP IDE executeCode tool parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MCPExecuteCodeParams {
    /// The code to be executed on the kernel
    pub code: String,
}