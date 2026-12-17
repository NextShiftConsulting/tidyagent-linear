# Adding a recipe

A recipe is one small binary that wraps one Linear GraphQL operation.
Keep it thin: all HTTP, auth, pagination and error handling live in the
`tidy-linear` engine crate.

## Steps

1. **Check the name.** Recipe names are `tidy-<verb>-<object>` using
   glossary verbs (`check`, `list`, `read`, `write`…). If no glossary
   verb covers the action, stop — a new word needs Rudy's decision
   before it ships (see NAMING-REVIEW.md).
2. **Add the engine call** in `tidy-linear` — one method on
   `LinearClient` returning typed data (`Issue`, `Comment`, `Page<T>`,
   or a new `#[derive(Serialize, Deserialize)]` struct).
3. **Create the crate.** Copy the smallest existing recipe
   (`tidy-check-access` is 40 lines): `crates/tidy-<name>/Cargo.toml`
   depends on `tidy-linear`, `serde_json`, `clap`; `src/main.rs` parses
   args, calls the client, prints JSON.
4. **Follow the output contract.** JSON to stdout; pagination cursors
   and progress to stderr; errors as
   `<program>/<problem> <group>: <message>` via
   `LinearError::code()`/`group()`.
5. **Update NAMING-REVIEW.md** with the new names, collision checks and
   any open words.

## The environment rule

Every `std::env::var` read lives in the engine — nowhere else. That
makes the cookbook's credential surface enumerable by a static
`rg 'env::var'` scan. A recipe that reads the environment directly
breaks the invariant: add the variable to the engine and pass the
value through.

## Testing

New engine calls get a stub-server test in `tidy-linear`'s test module.
`LinearClient::with_base` plus `TIDY_LINEAR_API` is the seam — tests
exercise real HTTP against a local listener, zero credentials, zero
external network. CI runs `cargo fmt --check`,
`clippy -D warnings` and `cargo test` on every push and PR.

## What not to do

- No credentials in code, config or logs. `LinearClient::from_env()`
  reads `LINEAR_API_KEY`; nothing else may touch a store or file.
- No invented verbs. `create`, `move`, `post`, `handle`, `process` are
  not glossary words.
- No partial output formats. Stdout is always valid JSON.
- No side effects without a name that says so — creating, patching and
  commenting must be visible in the recipe name and docs.
