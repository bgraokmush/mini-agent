mod enums;
mod structs;
use std::io::{self, Write};
use structs::{ChatRequest, ChatResponse, Message};

const AGENT_URL: &str = "http://localhost:11434/api/chat";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut req = ChatRequest::new();

    let client = reqwest::Client::new();
    loop {
        let mut user_message = String::new();

        print!("User: ");
        io::stdout().flush()?;

        let read_from_user = io::stdin().read_line(&mut user_message)?;

        if user_message.trim().eq("exit") || read_from_user == 0 {
            break;
        };

        req.messages.push(Message::user(user_message.trim()));

        loop {
            let res = client
                .post(AGENT_URL)
                .json(&req)
                .send()
                .await?
                .error_for_status()?
                .json::<ChatResponse>()
                .await?;

            let calls = res.message.tool_calls.clone().unwrap_or_default();

            if calls.is_empty() {
                println!("{} - Response: {}", res.model, res.message.content);
            }

            req.messages.push(res.message);

            if calls.is_empty() {
                break;
            }

            for call in calls {
                let call_result = call.run();

                //todo: remove me
                println!("[tool] {} {}", call.function.name, call.function.arguments);

                req.messages
                    .push(Message::tool(&call.function.name, &call_result));
            }
        }
    }

    Ok(())
}
