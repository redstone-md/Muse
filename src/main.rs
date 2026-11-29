mod app;
mod config;
mod domain;
mod error;
mod mcp;
mod media;
mod present;
mod scrape;

use std::sync::Arc;

use clap::{Parser, Subcommand};
use tracing_subscriber::EnvFilter;

use crate::app::Muse;
use crate::config::Settings;
use crate::domain::{Query, SourceId};
use crate::error::MuseError;
use crate::mcp::MuseServer;
use crate::present::Text;

/// Design and concept inspiration search across Pinterest, Behance, Dribbble and more.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the MCP server on stdio.
    Serve,
    /// Open a browser window to sign in to a source.
    Login { source: String },
    /// Search from the terminal and print the results.
    Search {
        query: String,
        /// Source keys, comma separated; default is every site that needs no login.
        #[arg(short, long, value_delimiter = ',')]
        sources: Vec<String>,
        #[arg(short = 'n', long, default_value_t = 12)]
        per_source: usize,
    },
    /// List sources.
    Sources,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_env("MUSE_LOG").unwrap_or_else(|_| EnvFilter::new("warn")))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let cli = Cli::parse();
    if let Command::Sources = cli.command {
        print!("{}", Text::sources());
        return Ok(());
    }
    let muse = Arc::new(Muse::new(&Settings::from_env()?)?);
    let outcome = run(cli.command, &muse).await;
    muse.shutdown().await;
    outcome
}

async fn run(command: Command, muse: &Arc<Muse>) -> anyhow::Result<()> {
    match command {
        Command::Serve => MuseServer::new(muse.clone()).run().await,
        Command::Login { source } => {
            let source: SourceId = source.parse().map_err(MuseError::Invalid)?;
            eprintln!("Sign in to {source} in the window, then close it.");
            muse.login(source).await?;
            eprintln!("Saved.");
            Ok(())
        }
        Command::Search { query, sources, per_source } => {
            let query = Query::parse(&query)?;
            let sources = SourceId::parse_list(&sources)?;
            let report = muse.search(&query, &sources, per_source, true).await?;
            print!("{}", Text::search(&format!("\"{}\"", query.as_str()), &report));
            Ok(())
        }
        Command::Sources => Ok(()),
    }
}
