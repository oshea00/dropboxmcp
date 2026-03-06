mod client;
mod commands;
mod mcp_server;
mod models;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};

use client::DropboxClient;

#[derive(Parser)]
#[command(name = "dropboxmcp", about = "Dropbox file downloader CLI and MCP server")]
struct Cli {
    /// Run as MCP stdio server
    #[arg(long)]
    mcp: bool,

    /// Dropbox access token (alternative to DROPBOX_ACCESS_TOKEN env var)
    #[arg(long)]
    token: Option<String>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// List folder contents
    Ls {
        /// Dropbox folder path (default: root)
        #[arg(default_value = "")]
        path: String,

        /// Show long format with size and modified date
        #[arg(short, long)]
        long: bool,
    },
    /// Download a file from Dropbox
    Download {
        /// Dropbox file path to download
        path: String,

        /// Output filename (default: same as source filename)
        #[arg(short, long)]
        output: Option<String>,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.mcp {
        return mcp_server::run(cli.token).await;
    }

    let Some(command) = &cli.command else {
        bail!("A subcommand is required when not running in --mcp mode. Use --help for usage.");
    };

    let client = match cli.token {
        Some(ref t) => DropboxClient::new(t.clone()),
        None => DropboxClient::from_env()?,
    };

    match command {
        Commands::Ls { path, long } => {
            commands::ls::run(&client, path, *long).await?;
        }
        Commands::Download { path, output } => {
            commands::download::run(&client, path, output.as_deref()).await?;
        }
    }

    Ok(())
}
