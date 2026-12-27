use serde::{Deserialize, Serialize};

use crate::structs::tool_call::ToolCall;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_name: Option<String>,
}

impl Message {
    pub fn user(message: &str) -> Self {
        Message {
            role: "user".to_string(),
            content: message.to_string(),
            tool_calls: None,
            tool_name: None,
        }
    }

    pub fn system(message: &str) -> Self {
        Message {
            role: "system".to_string(),
            content: message.to_string(),
            tool_calls: None,
            tool_name: None,
        }
    }

    pub fn tool(name: &str, content: &str) -> Self {
        Message {
            role: "tool".to_string(),
            content: content.to_string(),
            tool_calls: None,
            tool_name: Some(name.to_string()),
        }
    }
}
