//! `tidy-check-linear` — proves the Linear API key and names the user
//! and organization. Wraps the `viewer` query. No side effects.
//! Always prints the probe contract on stdout — `status` says ok/fail
//! and `env_vars` declares what the cookbook reads — so callers can
//! report readiness without scraping stderr.

use clap::Parser;
use std::process::ExitCode;
use tidy_linear::LinearClient;

#[derive(Parser)]
#[command(about = "Proves the Linear API key and names the user and organization.")]
struct Args {}

fn fail(e: &tidy_linear::LinearError) -> ExitCode {
    eprintln!("{} {}: {e}", e.code(), e.group());
    println!(
        "{}",
        serde_json::json!({
            "domain": tidy_linear::DOMAIN,
            "contract": tidy_linear::PROBE_CONTRACT,
            "env_vars": tidy_linear::ENV_VARS,
            "status": "fail",
            "error": { "code": e.code(), "group": e.group(), "message": e.to_string() },
        })
    );
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let _args = Args::parse();
    let client = match LinearClient::from_env() {
        Ok(c) => c,
        Err(e) => return fail(&e),
    };
    match client.check_access() {
        Ok(v) => {
            println!(
                "{}",
                serde_json::json!({
                    "domain": tidy_linear::DOMAIN,
                    "contract": tidy_linear::PROBE_CONTRACT,
                    "env_vars": tidy_linear::ENV_VARS,
                    "status": "ok",
                    "access": v,
                })
            );
            ExitCode::SUCCESS
        }
        Err(e) => fail(&e),
    }
}
