# tidyagent-linear

Linear cookbook for TidyAgent, by Next Shift Consulting LLC.

A cookbook is a set of recipes for one domain. Here each recipe is a
small command-line program named `tidy-<verb>-<object>` that wraps one
Linear GraphQL operation. Shared logic — HTTP, auth, pagination,
errors — lives in the `tidy-linear` engine crate so the recipes stay
thin.

TidyAgent is Next Shift Consulting's governed agent runtime (a separate
repository). These recipes run standalone today: they need only a
Linear API key.

## Surfaces

Two paths into Linear, same API and same credential plane:

- **This cookbook** — `tidy-*` binaries. Use it for scripts, lanes,
  headless agents, and anywhere an MCP host isn't wired.
- **The Linear MCP server** — conversational tools (`list_issues`,
  `save_issue`, `list_comments`). Use it inside MCP-capable agents.

Headless → cookbook; interactive → MCP.

## Build and run

```bash
cargo build                      # debug binaries
cargo build --release            # release binaries
```

Binaries land in `target/<profile>/` (or `$CARGO_TARGET_DIR/<profile>/`
when that variable is set). Each recipe is also installable:

```bash
cargo install --path crates/tidy-list-issues
```

## Credentials

Every recipe reads `LINEAR_API_KEY` from its environment. Set it any
way you like:

```bash
export LINEAR_API_KEY=lin_api_…        # direct
tidy-check-access
```

Inside Next Shift Consulting a credential gateway injects the same
variable at launch — the recipe sees only its environment either way.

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
| `tidy-check-access` | `viewer` | None. Proves the key; names user and org. |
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
tidy-check-access
# {"domain":"linear","contract":"prove-credential-name-identity",
#  "access":{"id":"u1","name":"Rudy","organization":{"name":"Next Shift",...}}}

tidy-list-issues --team NEX --status "In Progress" --limit 2
# {"id":"…","identifier":"NEX-320","title":"tidyagent-ldraw cookbook", ...}
# {"id":"…","identifier":"NEX-327","title":"Cookbook file format", ...}

tidy-read-issue NEX-320 --comments
# {"identifier":"NEX-320", ...}            ← the issue
# {"id":"c1","body":"…","user":{"display_name":"Rudy"}, ...}   ← comments after

tidy-write-issue --team NEX --title "..." --priority 3
# {"identifier":"NEX-331","url":"https://linear.app/.../NEX-331", ...}

tidy-update-issue NEX-320 --status "In Review"
tidy-write-comment NEX-320 --body "verified on main @ 8db0d35"
```

## Adding a recipe

See [docs/ADDING-A-RECIPE.md](docs/ADDING-A-RECIPE.md). Public names are
reviewed against [docs/NAMING-REVIEW.md](docs/NAMING-REVIEW.md).

## Development

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## License

Apache-2.0. See `LICENSE` and `NOTICE`.
