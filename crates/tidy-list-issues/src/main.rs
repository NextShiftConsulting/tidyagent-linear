//! `tidy-list-issues` — shows issues matching filters.
//! Wraps the `issues` query. Cursor-paginated; `--all` follows cursors.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::{IssueFilter, LinearClient};

#[derive(Parser)]
#[command(about = "Shows issues matching the given filters.")]
struct Args {
    /// Team key (NEX) or UUID.
    #[arg(long)]
    team: Option<String>,
    /// Workflow state name (In Progress, Todo, ...). Team-scoped —
    /// see tidy-list-statuses.
    #[arg(long)]
    status: Option<String>,
    /// Label name. Team-scoped — see tidy-list-labels.
    #[arg(long)]
    label: Option<String>,
    /// Assignee display name.
    #[arg(long)]
    assignee: Option<String>,
    /// Follow cursors until the list ends.
    #[arg(long)]
    all: bool,
    /// Page size.
    #[arg(long, default_value_t = 50)]
    limit: u32,
    /// Resume from a cursor printed by an earlier run.
    #[arg(long, default_value = "")]
    cursor: String,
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

    let filter = IssueFilter {
        team_key: args.team,
        state_name: args.status,
        label_name: args.label,
        assignee_name: args.assignee,
    };

    let mut cursor = args.cursor;
    loop {
        match client.list_issues(&filter, args.limit, &cursor) {
            Ok(page) => {
                for i in &page.items {
                    println!("{}", serde_json::to_string(i).unwrap());
                }
                if !args.all || page.next_cursor.is_empty() {
                    if !page.next_cursor.is_empty() {
                        eprintln!("next_cursor: {}", page.next_cursor);
                    }
                    return ExitCode::SUCCESS;
                }
                cursor = page.next_cursor;
            }
            Err(e) => {
                eprintln!("{} {}: {e}", e.code(), e.group());
                return ExitCode::FAILURE;
            }
        }
    }
}
