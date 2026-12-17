//! `tidy-read-issue` — shows one issue, optionally its discussion.
//! Wraps `issue` and `issue.comments`. Accepts an identifier
//! (`NEX-123`) or a UUID.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Shows one issue; --comments prints the discussion after it.")]
struct Args {
    /// Issue identifier (NEX-123) or UUID.
    issue: String,
    /// Also print the issue's comments, oldest first.
    #[arg(long)]
    comments: bool,
    /// Max comments to print.
    #[arg(long, default_value_t = 50)]
    limit: u32,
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

    match client.read_issue(&args.issue) {
        Ok(i) => println!("{}", serde_json::to_string(&i).unwrap()),
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    }

    if args.comments {
        match client.read_comments(&args.issue, args.limit) {
            Ok(cs) => {
                for c in &cs {
                    println!("{}", serde_json::to_string(c).unwrap());
                }
            }
            Err(e) => {
                eprintln!("{} {}: {e}", e.code(), e.group());
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}
