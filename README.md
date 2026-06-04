# Tavily CLI

A lightning-fast web search tool and AI answer engine powered by [Tavily AI](https://tavily.com/). This CLI allows you to perform structured web searches and get direct AI-generated answers directly from your terminal.

## Features

- **Search**: Get structured snippets from the web with URLs and content descriptions.
- **Answer**: Leverage Tavily's AI agent to get direct answers to complex questions.
- **Fast & Lightweight**: Built with Rust for maximum performance.

## Installation

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (Cargo) installed on your system.
- A Tavily API key (get one at [tavily.com](https://tavily.com/)).

### Build from Source

```bash
git clone https://github.com/yourusername/tavily_cli.git
cd tavily_cli
cargo build --release
```

The binary will be available at `./target/release/tavily_cli`.

## Configuration

The CLI expects your Tavily API key to be stored in a file named `tavily_api.key` in the current directory by default.

```bash
echo "your_api_key_here" > tavily_api.key
```

Alternatively, you can specify a custom path using the `--api-key-file` flag:

```bash
tavily_cli --api-key-file path/to/key.txt search "your query"
```

## Usage

### Search

Perform a web search and return the top results:

```bash
tavily_cli search "Rust programming language"
```

Control the number of results:

```bash
tavily_cli search "SpaceX launch schedule" --max-results 3
```

### AI Answer

Get a direct answer to a question:

```bash
tavily_cli answer "What is the capital of France?"
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
