//! `tidy-list-statuses` — shows a team's workflow-state vocabulary.
//! Wraps `team.states`. State names are team-scoped in Linear — the
//! `id` printed here is what `tidy-update-issue --status` takes.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Shows a team's workflow states with their UUIDs.")]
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

    match client.list_statuses(&team.id) {
        Ok(states) => {
            for s in &states {
                println!("{}", serde_json::to_string(s).unwrap());
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            ExitCode::FAILURE
        }
    }
}
