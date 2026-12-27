use serde::{Deserialize, Serialize};

use crate::{enums::RoleEnum, structs::tool_call::ToolCall};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: RoleEnum,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_name: Option<String>,
}

impl Message {
    pub fn user(message: &str) -> Self {
        Message {
            role: RoleEnum::User,
            content: message.to_string(),
            tool_calls: None,
            tool_name: None,
        }
    }

    pub fn system(message: &str) -> Self {
        Message {
            role: RoleEnum::Assistant,
            content: message.to_string(),
            tool_calls: None,
            tool_name: None,
        }
    }

    pub fn tool(name: &str, content: &str) -> Self {
        Message {
            role: RoleEnum::Tool,
            content: content.to_string(),
            tool_calls: None,
            tool_name: Some(name.to_string()),
        }
    }
}
