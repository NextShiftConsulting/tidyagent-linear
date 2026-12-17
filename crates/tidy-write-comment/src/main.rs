//! `tidy-write-comment` — appends a comment to an issue.
//! Wraps `commentCreate`. This is how lanes report back.

use clap::Parser;
use std::io::{IsTerminal, Read};
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Appends a comment to an issue. Prints the comment id.")]
struct Args {
    /// Issue identifier (NEX-123) or UUID.
    issue: String,
    /// Comment body (markdown). Reads piped stdin when omitted.
    #[arg(long)]
    body: Option<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let body = match args.body {
        Some(b) => b,
        None if !std::io::stdin().is_terminal() => {
            let mut buf = String::new();
            if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
                eprintln!("tidy-write-comment/input fix_the_input: stdin: {e}");
                return ExitCode::FAILURE;
            }
            buf
        }
        None => String::new(),
    };
    if body.trim().is_empty() {
        eprintln!("tidy-write-comment/empty_body fix_the_input: comment body is empty");
        return ExitCode::FAILURE;
    }

    let client = match LinearClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    // commentCreate wants the issue UUID; resolve identifiers.
    let issue = match client.read_issue(&args.issue) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };

    match client.write_comment(&issue.id, &body) {
        Ok(id) => {
            println!(
                "{}",
                serde_json::to_string(&serde_json::json!({
                    "issue": issue.identifier, "comment_id": id
                }))
                .unwrap()
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
