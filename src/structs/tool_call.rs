use serde::{Deserialize, Serialize};

use crate::enums::ToolEnum;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub function: FunctionCall,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: serde_json::Value,
}

impl ToolCall {
    pub fn run(&self) -> String {
        match ToolEnum::from_name(&self.function.name) {
            Some(ToolEnum::ReadFile) => self.read_file(),
            None => format!("Error: unknown tool {}", self.function.name),
        }
    }

    fn read_file(&self) -> String {
        let path = self.function.arguments["path"].as_str().unwrap_or("");

        match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => format!("Error: {e}"),
        }
    }
}
