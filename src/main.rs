mod agent;
mod enums;
mod structs;

use std::io::{self, Write};

use agent::Agent;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut agent = Agent::new();

    while let Some(input) = read_input()? {
        let answer = agent.ask(&input).await?;
        println!("{}: {}", answer.model, answer.message.content)
    }

    Ok(())
}

fn read_input() -> io::Result<Option<String>> {
    print!("User: ");
    io::stdout().flush()?;

    let mut line = String::new();
    let bytes = io::stdin().read_line(&mut line)?;
    let line = line.trim();

    if bytes == 0 || line == "exit" {
        return Ok(None);
    }
    Ok(Some(line.to_string()))
}
