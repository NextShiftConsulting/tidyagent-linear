//! `tidy-check-access` — proves the Linear API key and names the user
//! and organization. Wraps the `viewer` query. No side effects.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Proves the Linear API key and names the user and organization.")]
struct Args {}

fn main() -> ExitCode {
    let _args = Args::parse();
    let client = match LinearClient::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{} {}: {e}", e.code(), e.group());
            return ExitCode::FAILURE;
        }
    };
    match client.check_access() {
        Ok(v) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "domain": tidy_linear::DOMAIN,
                    "contract": tidy_linear::PROBE_CONTRACT,
                    "access": v,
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
