use crate::enums::ToolEnum;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::path::PathBuf;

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
            Some(ToolEnum::WriteFiles) => self.write_files(),
            None => format!("Error: unknown tool {}", self.function.name),
        }
    }
    fn get_path(&self) -> &str {
        return self.function.arguments["path"].as_str().unwrap_or("");
    }

    fn safe_path(&self) -> Result<PathBuf, String> {
        let path = self.get_path();

        let root = std::env::current_dir()
            .and_then(|dir| dir.canonicalize())
            .map_err(|e| format!("Error? {}", e))?;

        let full = root
            .join(path)
            .canonicalize()
            .map_err(|e| format!("Error? {}", e))?;

        if !full.starts_with(&root) {
            return Err(format!("Error: {path} is outside the project folder"));
        }

        Ok(full)
    }

    fn safe_write_path(&self) -> Result<PathBuf, String> {
        let path = self.get_path();

        let root = std::env::current_dir()
            .and_then(|dir| dir.canonicalize())
            .map_err(|e| format!("Error: {e}"))?;

        let full = root.join(path);

        let (Some(parent), Some(name)) = (full.parent(), full.file_name()) else {
            return Err(format!("Error: {path} is not a file path"));
        };

        let parent = parent.canonicalize().map_err(|e| format!("Error: {e}"))?;
        let target = parent.join(name);

        if !parent.starts_with(&root) || target.is_symlink() {
            return Err(format!("Error: {path} is outside the project folder"));
        }

        Ok(target)
    }

    fn confirm(question: &str) -> bool {
        print!("{question} (y/n): ");
        if io::stdout().flush().is_err() {
            return false;
        }

        let mut answer = String::new();
        match io::stdin().read_line(&mut answer) {
            Ok(_) => answer.trim().eq_ignore_ascii_case("y"),
            Err(_) => false,
        }
    }

    fn read_file(&self) -> String {
        let path = match self.safe_path() {
            Ok(path) => path,
            Err(e) => return e,
        };

        match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => format!("Error: {e}"),
        }
    }

    fn list_files(&self) -> String {
        let path = match self.safe_path() {
            Ok(path) => path,
            Err(e) => return e,
        };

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

    fn write_files(&self) -> String {
        let path = match self.safe_write_path() {
            Ok(path) => path,
            Err(e) => return e,
        };

        let Some(content) = self.function.arguments["content"].as_str() else {
            return "Error: content is missing".to_string();
        };

        println!("--- {} ---", path.display());
        println!("{content}");
        println!("---");

        if !Self::confirm("Write this file?") {
            return "Error: the user declined this write. Do not retry.".to_string();
        }

        match std::fs::write(&path, content) {
            Ok(()) => format!("Wrote {} bytes to {}", content.len(), self.get_path()),
            Err(e) => format!("Error: {e}"),
        }
    }
}
