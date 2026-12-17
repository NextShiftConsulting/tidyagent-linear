//! `tidy-list-labels` — shows a team's label vocabulary.
//! Wraps `team.labels`. Labels are team-scoped in Linear — the `id`
//! printed here is what `tidy-update-issue --labels` takes.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Shows a team's labels with their UUIDs.")]
struct Args {
    /// Team key (NEX) or UUID.
    #[arg(long)]
    team: String,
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

    match client.list_labels(&team.id) {
        Ok(labels) => {
            for l in &labels {
                println!("{}", serde_json::to_string(l).unwrap());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
