# tidyagent-linear

Linear cookbook for TidyAgent, by Next Shift Consulting LLC.

A cookbook is a set of small programs for one service. Here each
program is named `tidy-<verb>-<object>` — what it does, then what it
does it to — and asks Linear's API to do that one thing. Shared
logic — HTTP, auth, pagination, errors — lives in the `tidy-linear`
engine crate so the programs stay thin.

TidyAgent is Next Shift Consulting's governed agent runtime (a separate
repository). These recipes run standalone today: they need only a
Linear API key.

## Surfaces

Two ways to talk to Linear — pick the one that fits the job.

- **This repo** gives you the `tidy-*` programs. Each does one thing,
  always the same way, and prints JSON you can pipe into other tools.
- **Linear's MCP server** gives an agent a wider set of tools —
  search, attachments, documents — inside apps that support MCP. It
  is installed separately; it is not part of this repo.

Doing something once, in a chat? The MCP server is the comfortable
path. Doing it the same way every night, in a script or on a machine
with no agent? That is what these programs are for.

## Install

**Windows** — PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/NextShiftConsulting/tidyagent-linear/releases/download/v0.1.0/tidy-check-linear-installer.ps1 | iex"
```

**macOS / Linux**:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/NextShiftConsulting/tidyagent-linear/releases/download/v0.1.0/tidy-check-linear-installer.sh | sh
```

That installs `tidy-check-linear`. Swap the recipe name for the
others — `tidy-list-issues`, `tidy-read-issue`, and so on; every
recipe has an installer on the
[Releases](https://github.com/NextShiftConsulting/tidyagent-linear/releases)
page.

## Credentials

Every recipe reads `LINEAR_API_KEY` from its environment. Let a
credential service put it there when the recipe starts. If you do not
have one, use a password manager that can start a program with a key
in its environment.

Do not put the key in a file or type it into a command: the shell
saves what you type.

Required token: a Linear **personal API key** (`lin_api_…`). The key
rides the `Authorization` header verbatim — Linear's form, no `Bearer`
prefix.

**Test seam.** `TIDY_LINEAR_API` overrides the API base URL at client
construction — it exists so tests can exercise real HTTP against a
local stub with zero credentials and zero external network. It is not
a credential; it is never required.

## Recipes

| Recipe | Linear operation | Side effects |
|---|---|---|
| `tidy-check-linear` | `viewer` | None. Proves the key; names user and org. |
| `tidy-list-issues` | `issues` | None. `--team/--status/--label/--assignee` filters; `--all` follows cursors. |
| `tidy-read-issue` | `issue`, `issue.comments` | None. `--comments` prints the discussion. |
| `tidy-write-issue` | `issueCreate` | **Creates an issue.** `--team` takes a key or UUID; `--description` or piped stdin. |
| `tidy-update-issue` | `issueUpdate` | **Patches an issue.** Only given fields change; `--status` takes a name or UUID. |
| `tidy-write-comment` | `commentCreate` | **Appends a comment.** `--body` or piped stdin. |
| `tidy-list-statuses` | `team.states` | None. State names are team-scoped; prints UUIDs for `--status`. |
| `tidy-list-labels` | `team.labels` | None. Prints UUIDs for `--labels`. |

## Output conventions

- **Stdout is JSON.** Single results print one JSON object; lists
  print JSON lines (one object per line). `next_cursor`, when there is
  more, goes to **stderr** so piping stdout stays clean.
- **Errors print `<program>/<problem> <group>: <message>` on stderr** —
  e.g. `tidy-linear/rate_limited try_again_later: rate limited by
  Linear; retry after 30s`. The group names the caller's next action:
  `fix_the_input`, `fix_the_settings`, `ask_for_permission`,
  `try_again_later`, `report_a_bug`.

## Examples

```bash
tidy-check-linear
# {"domain":"linear","contract":"prove-credential-name-identity",
#  "access":{"id":"u1","name":"Ada","organization":{"name":"Next Shift",...}}}

tidy-list-issues --team NEX --status "In Progress" --limit 2
# {"id":"…","identifier":"NEX-320","title":"tidyagent-ldraw cookbook", ...}
# {"id":"…","identifier":"NEX-327","title":"Cookbook file format", ...}

tidy-read-issue NEX-320 --comments
# {"identifier":"NEX-320", ...}            ← the issue
# {"id":"c1","body":"…","user":{"display_name":"Ada"}, ...}    ← comments after

tidy-write-issue --team NEX --title "..." --priority 3
# {"identifier":"NEX-331","url":"https://linear.app/.../NEX-331", ...}

tidy-update-issue NEX-320 --status "In Review"
tidy-write-comment NEX-320 --body "verified on main @ 8db0d35"
```

## Adding new recipes

A recipe is one small program that wraps one API call — adding one
is the normal way to make this cookbook do more, not a big rewrite.
[docs/ADDING-A-RECIPE.md](docs/ADDING-A-RECIPE.md) walks through a
whole example end to end; public names are reviewed against
[docs/NAMING-REVIEW.md](docs/NAMING-REVIEW.md). Share what you build
by opening a pull request — or publish your own `tidyagent-<domain>`
repository and `tidy-get` installs it the same way.

You need [Rust](https://rustup.rs) installed to work on this repo.
Clone it, then:

```bash
cargo build                      # build all recipes
cargo install --path crates/tidy-list-issues   # install one
```

To check your work before sending it — `cargo clippy` checks the
code for problems and `cargo test` runs the tests that prove it
still works:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
