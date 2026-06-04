use clap::{Parser, Subcommand};
use reqwest::Client;
use serde::{Deserialize};
use serde_json::json;
use std::fs;

// Clap CLI structure
#[derive(Parser)]
#[command(name = "tavily_cli")]
#[command(about = "A lightning-fast web search tool powered by Tavily AI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Path to the API key file
    #[arg(global = true, long, short, default_value = "tavily_api.key")]
    api_key_file: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Perform a regular web search and return structured snippets
    Search {
        query: String,
        #[arg(short, long, default_value_t = 5)]
        max_results: u32,
    },
    /// Use Tavily's AI agent to answer a question directly
    Answer {
        query: String,
    },
}

// Structs to deserialize the Tavily API response
#[derive(Deserialize, Debug)]
struct SearchResult {
    title: String,
    url: String,
    content: String,
}

#[derive(Deserialize, Debug)]
struct SearchResponse {
    results: Vec<SearchResult>,
    // The 'answer' field is only present for some queries, so we make it optional.
    answer: Option<String>,
}

const TAVILY_API_URL: &str = "https://api.tavily.com/search";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let api_key = match fs::read_to_string(&cli.api_key_file) {
        Ok(key) => key.trim().to_string(),
        Err(e) => {
            eprintln!(
                "Error: Could not read API key file at '{}'.\nDetails: {}",
                &cli.api_key_file, e
            );
            std::process::exit(1);
        }
    };
    let client = Client::new();

    match &cli.command {
        Commands::Search { query, max_results } => {
            println!("Searching for: \"{}\"...\n", query);

            let body = json!({
                "api_key": api_key,
                "query": query,
                "search_depth": "basic",
                "max_results": *max_results
            });

            let res = client.post(TAVILY_API_URL).json(&body).send().await?;
            let response_data = res.json::<SearchResponse>().await?;

            for (idx, result) in response_data.results.iter().enumerate() {
                println!("{}. \x1b[1;32m{}\x1b[0m", idx + 1, result.title);
                println!("   URL:  \x1b[4;34m{}\x1b[0m", result.url);
                println!("   Info: {}\n", result.content);
            }
        }
        Commands::Answer { query } => {
            println!("Asking Tavily: \"{}\"...\n", query);

            let body = json!({
                "api_key": api_key,
                "query": query,
                "search_depth": "advanced"
            });

            let res = client.post(TAVILY_API_URL).json(&body).send().await?;
            let response_data = res.json::<SearchResponse>().await?;

            println!("\x1b[1;35m--- AI Generated Answer ---\x1b[0m");
            // Use the dedicated 'answer' field if available, otherwise fallback to first result content.
            if let Some(answer) = response_data.answer {
                 println!("{}", answer);
            } else if let Some(result) = response_data.results.first() {
                println!("{}", result.content);
            } else {
                println!("No answer found.");
            }
            println!("\x1b[1;35m---------------------------\x1b[0m");
        }
    }

    Ok(())
}
