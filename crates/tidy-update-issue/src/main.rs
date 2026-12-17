//! `tidy-update-issue` — patches fields on an existing issue.
//! Wraps `issueUpdate`. Only the fields you pass are sent.
//! `--status` accepts a state name or its UUID — names resolve
//! against the issue's team (see tidy-list-statuses).

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::{IssueUpdate, LinearClient};

#[derive(Parser)]
#[command(about = "Patches fields on an existing issue. Only given fields change.")]
struct Args {
    /// Issue identifier (NEX-123) or UUID.
    issue: String,
    /// New title.
    #[arg(long)]
    title: Option<String>,
    /// New description (markdown).
    #[arg(long)]
    description: Option<String>,
    /// New workflow state — a name (In Progress) or a UUID from
    /// tidy-list-statuses.
    #[arg(long)]
    status: Option<String>,
    /// Assignee UUID.
    #[arg(long)]
    assignee: Option<String>,
    /// Label UUIDs, comma-separated (from tidy-list-labels).
    #[arg(long)]
    labels: Option<String>,
    /// Priority: 0 none, 1 urgent, 2 high, 3 medium, 4 low.
    #[arg(long)]
    priority: Option<u8>,
}

fn fail(e: &tidy_linear::LinearError) -> ExitCode {
    eprintln!("{} {}: {e}", e.code(), e.group());
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args = Args::parse();
    if args.title.is_none()
        && args.description.is_none()
        && args.status.is_none()
        && args.assignee.is_none()
        && args.labels.is_none()
        && args.priority.is_none()
    {
        eprintln!("tidy-update-issue/empty_update fix_the_input: no fields given to update");
        return ExitCode::FAILURE;
    }

    let client = match LinearClient::from_env() {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };

    // --status accepts a UUID or a team-scoped state name. Names need
    // the issue's team vocabulary to resolve.
    let state_id = match &args.status {
        Some(s) if s.chars().all(|c| c.is_ascii_hexdigit() || c == '-') && s.contains('-') => {
            Some(s.clone())
        }
        Some(name) => {
            let issue = match client.read_issue(&args.issue) {
                Ok(i) => i,
                Err(e) => return fail(&e),
            };
            let team_key = match issue.team.map(|t| t.key) {
                Some(k) if !k.is_empty() => k,
                _ => {
                    eprintln!(
                        "tidy-update-issue/no_team fix_the_input: issue has no team; pass a state UUID"
                    );
                    return ExitCode::FAILURE;
                }
            };
            let team = match client.resolve_team(&team_key) {
                Ok(t) => t,
                Err(e) => return fail(&e),
            };
            match client.list_statuses(&team.id) {
                Ok(states) => match states.iter().find(|s| s.name.eq_ignore_ascii_case(name)) {
                    Some(s) => Some(s.id.clone()),
                    None => {
                        let known: Vec<&str> = states.iter().map(|s| s.name.as_str()).collect();
                        eprintln!(
                            "tidy-update-issue/unknown_state fix_the_input: '{name}' is not a state of team {} (known: {})",
                            team.key,
                            known.join(", ")
                        );
                        return ExitCode::FAILURE;
                    }
                },
                Err(e) => return fail(&e),
            }
        }
        None => None,
    };

    let patch = IssueUpdate {
        title: args.title,
        description: args.description,
        state_id,
        assignee_id: args.assignee,
        label_ids: args
            .labels
            .map(|l| l.split(',').map(|s| s.trim().to_string()).collect()),
        priority: args.priority,
    };

    match client.update_issue(&args.issue, &patch) {
        Ok(i) => {
            println!("{}", serde_json::to_string(&i).unwrap());
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}
