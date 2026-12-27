use crate::structs::{ChatRequest, ChatResponse, Message};

pub struct Agent {
    client: reqwest::Client,
    request: ChatRequest,
}

impl Agent {
    const AGENT_URL: &str = "http://localhost:11434/api/chat";
    const MAX_TURNS: u8 = 10;

    pub fn new() -> Self {
        Agent {
            client: reqwest::Client::new(),
            request: ChatRequest::new(),
        }
    }

    async fn send(&self) -> anyhow::Result<ChatResponse> {
        let response = self
            .client
            .post(Self::AGENT_URL)
            .json(&self.request)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await?;
            anyhow::bail!("{status}: {body}");
        }

        Ok(response.json::<ChatResponse>().await?)
    }

    pub async fn ask(&mut self, input: &str) -> anyhow::Result<ChatResponse> {
        self.request.messages.push(Message::user(input.trim()));

        for _ in 0..Self::MAX_TURNS {
            let res = self.send().await?;

            let calls = res.message.tool_calls.clone().unwrap_or_default();

            self.request.messages.push(res.message.clone());

            if calls.is_empty() {
                return Ok(res);
            }

            for call in calls {
                let call_result = call.run();

                //todo: remove me
                println!("[tool] {} {}", call.function.name, call.function.arguments);

                self.request
                    .messages
                    .push(Message::tool(&call.function.name, &call_result));
            }
        }

        anyhow::bail!("Stopped after {} turns", Self::MAX_TURNS);
    }
}
