use serde::Serialize;

use crate::{
    enums::ToolEnum,
    structs::{Message, Tool},
};

#[derive(Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub stream: bool,
    pub think: bool,
    pub messages: Vec<Message>,
    pub tools: Vec<Tool>,
}

impl ChatRequest {
    pub fn new() -> Self {
        ChatRequest {
            model: "qwen3.5:2b".to_string(),
            stream: false,
            think: false,
            messages: vec![Message::system(
                "You are a file assistant running on the user's computer. \
                 You CAN read local files by calling the read_file tool. \
                 When the user mentions a file, call read_file first. \
                 Never ask the user to upload or paste a file.",
            )],
            tools: ToolEnum::all_definitions(),
        }
    }
}
