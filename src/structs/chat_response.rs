use serde::Deserialize;

use crate::structs::Message;

#[derive(Deserialize)]
pub struct ChatResponse {
    pub model: String,
    pub message: Message,
}
