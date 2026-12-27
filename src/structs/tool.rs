use serde::{Deserialize, Serialize};

use crate::enums::ToolEnum;

#[derive(Deserialize, Serialize)]
pub struct Tool {
    #[serde(rename = "type")]
    pub kind: String,
    pub function: ToolFunction,
}

#[derive(Deserialize, Serialize)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

impl Tool {
    pub fn read_file() -> Self {
        Tool {
            kind: "function".to_string(),
            function: ToolFunction {
                name: ToolEnum::ReadFile.as_str().to_string(),
                description: "Read a text file and return its content".to_string(),
                parameters: serde_json::json!({ 
                    "type": "object",
                    "properties": { "path": { "type": "string", "description": "File path" } },
                    "required": ["path"] }),
            },
        }
    }


    pub fn list_files() -> Self {
        Tool {
            kind: "function".to_string(),
            function: ToolFunction {
                name: ToolEnum::ListFiles.as_str().to_string(),
                description: "List files and folders in a directory. Use \".\" for the current directory".to_string(),
                parameters: serde_json::json!({ 
                    "type": "object",
                    "properties": { "path": { "type": "string", "description": "File path" } },
                    "required": ["path"] }),
            },
        }
    }
    
    pub(crate) fn write_files() -> Tool {
        Tool {
            kind: "function".to_string(),
            function: ToolFunction {
                name: ToolEnum::WriteFiles.as_str().to_string(),
                description: "Create a text file or overwrite an existing one with the given content.".to_string(),
                parameters: serde_json::json!({ 
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "File path" },
                        "content": { "type": "string", "description": "Text to write into the file" }
                    },
                    "required": ["path", "content"] }),
            },
        }
    }
}
