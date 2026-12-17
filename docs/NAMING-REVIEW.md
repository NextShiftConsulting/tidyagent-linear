# Naming review — tidyagent-linear

Review against `NextShiftConsulting/tidyagent`:
`docs/COOKBOOK-ACCEPTANCE.md` rules, `docs/design/GLOSSARY-draft.md` words.

## Names reviewed

| Item | Name | Rule | Result |
|---|---|---|---|
| Cookbook | `tidyagent-linear` | `tidyagent-<domain>` | Pass |
| Engine crate | `tidy-linear` | `tidy-<thing>` | Pass |
| Recipe | `tidy-check-access` | verb `check` is glossary §1 | Pass, object open (below) |
| Recipe | `tidy-list-issues` | verb `list`, object is a noun | Pass |
| Recipe | `tidy-read-issue` | verb `read` is glossary §3 | Pass |
| Recipe | `tidy-write-issue` | verb `write` (export/create) | Pass |
| Recipe | `tidy-update-issue` | verb open (below) | Pending Rudy |
| Recipe | `tidy-write-comment` | verb `write`; object open (below) | Pending Rudy |
| Recipe | `tidy-list-statuses` | verb `list` | Pass |
| Recipe | `tidy-list-labels` | verb `list` | Pass |
| Error codes | `tidy-linear/token_missing`, `tidy-linear/rate_limited`, `tidy-linear/api`, `tidy-linear/http`, `tidy-update-issue/empty_update`, `tidy-update-issue/no_team`, `tidy-update-issue/unknown_state`, `tidy-write-issue/input`, `tidy-write-comment/input`, `tidy-write-comment/empty_body` | `<program>/<problem>` | Pass |
| Types | `LinearClient`, `LinearError`, `Viewer`, `Org`, `Issue`, `Named`, `Team`, `TeamRef`, `LabelConn`, `VocabItem`, `Comment`, `Page`, `IssueFilter` | — | Pass |
| Methods | `check_access`, `list_issues`, `read_issue`, `read_comments`, `write_issue`, `update_issue`, `write_comment`, `list_statuses`, `list_labels`, `resolve_team` | mirror recipe names | Pass |
| Env var | `LINEAR_API_KEY` | not a glossary surface; standard Linear term | Noted |

## Collisions found

- crates.io: all nine crate names checked 2026-12-17 — free.
- GitHub: no `tidyagent-linear` repository before this one.
- `tidy-check-access` is intentionally the same name as in
  tidyagent-slack and tidyagent-substack — the shared probe contract
  (same name ⇒ same contract, tidyagent/docs/ADDING-A-RECIPE.md).

## Not in glossary — sent to Rudy

| Word | Where used | Proposal |
|---|---|---|
| `access` | `tidy-check-access` | Same word as the other two cookbooks — decide once for all. |
| `update` | `tidy-update-issue` | `update` IS a glossary word (§1: "moves extensions to newer approved versions"), but its meaning there is extension-versioning. Using it for "patch fields on an issue" extends the word's meaning — rule 1 needs Rudy's call. Alternative: rename to `tidy-write-issue --id <issue>` (patch as a form of write), which costs the create/patch distinction rule 5 wants. |
| `issue`, `comment`, `status`, `label` | recipe objects, Linear domain nouns | Linear-native terms; recommend accepting as domain vocabulary. `status` was chosen over Linear's internal `state` because it names the user's intent. |

## Choices made to avoid new words

- Filing an issue uses `write` (export results), not `create`/`file` —
  not glossary words.
- Moving an issue's state is `update`, not `move`/`transition` — a
  patch on named fields.
- Vocabulary discovery is `list` (`list-statuses`, `list-labels`), not
  `describe`/`inspect` — same contract as every other list recipe.
- Comments are written with `write-comment`, not `reply`/`post` —
  `post` is not a glossary verb; a comment is an export of text.
