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
            Some(ToolEnum::ListFiles) => self.list_files(),
            None => format!("Error: unknown tool {}", self.function.name),
        }
    }
    fn get_path(&self) -> &str {
        return self.function.arguments["path"].as_str().unwrap_or("");
    }

    fn read_file(&self) -> String {
        let path = self.get_path();
        let path = if path.is_empty() { "." } else { path };

        match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => format!("Error: {e}"),
        }
    }

    fn list_files(&self) -> String {
        let path = self.get_path();

        let path = if path.is_empty() { "." } else { path };

        let entries = match std::fs::read_dir(path) {
            Ok(entries) => entries,
            Err(e) => return format!("Error: {e}"),
        };

        return entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect::<Vec<String>>()
            .join("\n");
    }
}
