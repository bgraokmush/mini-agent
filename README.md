# mini-agent

A small AI agent written in Rust from scratch, without an agent framework. It runs locally with [Ollama](https://ollama.com), so it needs no API key.

I am building it step by step to learn how agents work.

## What it does

You chat with a local model in the terminal. The model can ask to use a tool, the program runs it, and the result goes back to the model until it has an answer.

| Tool | What it does |
|---|---|
| `read_file` | Reads a text file |
| `list_files` | Lists the files in a folder |
| `write_files` | Creates or overwrites a text file, after asking you first |

## Run it

You need a recent stable [Rust](https://rustup.rs) toolchain and Ollama running on its default port.

```bash
ollama pull qwen3.5:2b
cargo run
```

Then ask something:

```
User: Which files are in the src folder? Then read main.rs and explain it.
[tool] list_files {"path":"src"}
[tool] read_file {"path":"src/main.rs"}
qwen3.5:2b: ...
```

When the agent wants to write a file, it shows the content and asks for approval. Type `y` to allow it; any other answer declines. Type `exit` to quit.

To use another model, change `model` in `src/structs/chat_request.rs`. The model must support tool calling.

## Safety limits

- Tools only work inside the folder you start the program from.
- Files are written only after you approve.
- The agent stops after 10 turns per question.

This is a learning project, not a sandbox. Start it in a folder whose files you are fine with the model reading.

## Code layout

| File | Role |
|---|---|
| `src/main.rs` | Reads input and prints answers |
| `src/agent.rs` | Talks to Ollama and runs the agent loop |
| `src/enums/tool_enum.rs` | The list of available tools |
| `src/structs/tool.rs` | Tool descriptions sent to the model |
| `src/structs/tool_call.rs` | Runs the tools and checks paths |

## Next

- [ ] General-purpose system prompt
- [ ] Tests
- [ ] Saved conversations
- [ ] Other models and providers
- [ ] Streaming answers
- [ ] Terminal UI
