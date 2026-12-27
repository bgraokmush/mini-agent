use serde::Serialize;

use crate::structs::Message;

#[derive(Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub stream: bool,
    pub think: bool,
    pub messages: Vec<Message>,
}

impl ChatRequest {
    pub fn new() -> Self {
        ChatRequest {
            model: "qwen3.5:2b".to_string(),
            stream: false,
            think: false,
            messages: vec![],
        }
    }
}
