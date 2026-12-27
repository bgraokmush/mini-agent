mod structs;
use structs::{ChatRequest, ChatResponse, Message};

use std::io::{self, Write};

const AGENT_URL: &str = "http://localhost:11434/api/chat";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut req = ChatRequest::new();

    let client = reqwest::Client::new();

    loop {
        let mut user_message = String::new();

        print!("User: ");
        io::stdout().flush()?;

        let okunan = io::stdin().read_line(&mut user_message)?;

        if user_message.trim().eq("exit") || okunan == 0 {
            break;
        };

        req.messages.push(Message::user(user_message.trim()));

        let res = client
            .post(AGENT_URL)
            .json(&req)
            .send()
            .await?
            .error_for_status()?
            .json::<ChatResponse>()
            .await?;

        println!("{} - Response: {}", res.model, res.message.content);

        req.messages.push(res.message);
    }

    Ok(())
}
