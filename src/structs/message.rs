use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn user(message: &str) -> Self {
        Message {
            role: "user".to_string(),
            content: message.to_string(),
        }
    }
}
