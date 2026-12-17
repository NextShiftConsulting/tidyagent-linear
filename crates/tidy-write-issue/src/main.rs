//! `tidy-write-issue` — files a new issue in a team.
//! Wraps `issueCreate`. Prints the created issue — its `identifier`
//! (`NEX-123`) is the handle every other recipe takes.

use clap::Parser;
use std::io::{IsTerminal, Read};
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Files a new issue in a team. Prints the created issue.")]
struct Args {
    /// Team key (NEX) or UUID.
    #[arg(long)]
    team: String,
    /// Issue title.
    #[arg(long)]
    title: String,
    /// Description (markdown). Reads piped stdin when omitted.
    #[arg(long)]
    description: Option<String>,
    /// Priority: 0 none, 1 urgent, 2 high, 3 medium, 4 low.
    #[arg(long)]
    priority: Option<u8>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let client = match LinearClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    let team = match client.resolve_team(&args.team) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    let description = match args.description {
        Some(d) => Some(d),
        // Piped stdin carries the description; a terminal means none.
        None if !std::io::stdin().is_terminal() => {
            let mut buf = String::new();
            match std::io::stdin().read_to_string(&mut buf) {
                Ok(_) if !buf.trim().is_empty() => Some(buf),
                Ok(_) => None,
                Err(e) => {
                    eprintln!("tidy-write-issue/input fix_the_input: stdin: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        None => None,
    };

    match client.write_issue(&team.id, &args.title, description.as_deref(), args.priority) {
        Ok(i) => {
            println!("{}", serde_json::to_string(&i).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
