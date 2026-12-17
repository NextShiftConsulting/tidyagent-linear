//! `tidy-linear` — engine crate for the `tidyagent-linear` cookbook.
//!
//! Minimal Linear GraphQL API provider for the estate's coordination
//! plane. The credential plane is not part of this crate: callers
//! receive `LINEAR_API_KEY` from the `r-swarm-auth` gateway and pass it
//! to [`LinearClient::new`]; [`LinearClient::from_env`] is a thin
//! convenience for recipe binaries.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

const API: &str = "https://api.linear.app";

/// Domain tag — disambiguates same-named recipes across cookbooks.
/// Emitted by `tidy-check-linear` so the caller knows which
/// implementation answered.
pub const DOMAIN: &str = "linear";

/// Every environment variable this cookbook reads — the runtime form of
/// the greppable credential surface (see docs/ADDING-A-RECIPE.md).
pub const ENV_VARS: &[&str] = &["LINEAR_API_KEY", "TIDY_LINEAR_API"];

/// The shared probe contract. Every cookbook's `tidy-check-<domain>`
/// emits this exact string, which makes the rule "same name ⇒ same
/// contract" machine-checkable across cookbooks.
pub const PROBE_CONTRACT: &str = "prove-credential-name-identity";

/// Test seam: `TIDY_LINEAR_API` overrides the base URL at client
/// construction. Lets tests exercise real HTTP with zero credentials
/// and zero external network.
fn api_base() -> String {
    std::env::var("TIDY_LINEAR_API").unwrap_or_else(|_| API.to_string())
}

/// Error codes use the `<program>/<problem>` namespace. The user-facing
/// next action follows the error groups in the TidyAgents glossary §6.
#[derive(Debug, thiserror::Error)]
pub enum LinearError {
    /// `tidy-linear/token_missing` — Ask for permission.
    #[error("LINEAR_API_KEY is not set; resolve it through the credential gateway")]
    TokenMissing,

    /// `tidy-linear/rate_limited` — Try again later.
    #[error("rate limited by Linear; retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },

    /// `tidy-linear/api` — group depends on the GraphQL error code.
    #[error("linear api error: {code}")]
    Api { code: String },

    /// `tidy-linear/http` — Try again later (transport failure).
    #[error("http: {0}")]
    Http(#[from] reqwest::Error),
}

impl LinearError {
    /// Namespaced error code for records and logs.
    pub fn code(&self) -> &'static str {
        match self {
            Self::TokenMissing => "tidy-linear/token_missing",
            Self::RateLimited { .. } => "tidy-linear/rate_limited",
            Self::Api { .. } => "tidy-linear/api",
            Self::Http(_) => "tidy-linear/http",
        }
    }

    /// Glossary §6 error group: the caller's next action.
    pub fn group(&self) -> &'static str {
        match self {
            Self::TokenMissing => "ask_for_permission",
            Self::RateLimited { .. } | Self::Http(_) => "try_again_later",
            Self::Api { code } => match code.as_str() {
                "AUTHENTICATION_ERROR" | "FORBIDDEN" | "RESOURCE_NOT_ACCESSIBLE" => {
                    "ask_for_permission"
                }
                "NOT_FOUND" | "BAD_USER_INPUT" | "GRAPHQL_VALIDATION_FAILED" => "fix_the_input",
                "RATELIMITED" => "try_again_later",
                _ => "report_a_bug",
            },
        }
    }
}

#[derive(Debug, Clone)]
pub struct LinearClient {
    http: reqwest::blocking::Client,
    token: String,
    base: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Viewer {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub organization: Option<Org>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Org {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    #[serde(rename = "urlKey")]
    pub url_key: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub state: Option<Named>,
    #[serde(default)]
    pub assignee: Option<Named>,
    #[serde(default)]
    pub team: Option<TeamRef>,
    #[serde(default)]
    pub labels: Option<LabelConn>,
    #[serde(default)]
    pub priority: u8,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(default)]
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Named {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TeamRef {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
}

/// A vocabulary entry — workflow state or label — with its UUID.
/// Mutations take the `id`; humans read the `name`.
#[derive(Debug, Serialize, Deserialize)]
pub struct VocabItem {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LabelConn {
    #[serde(default)]
    pub nodes: Vec<Named>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Comment {
    pub id: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub user: Option<Named>,
    #[serde(default)]
    #[serde(rename = "createdAt")]
    pub created_at: String,
}

/// One page of results. `next_cursor` is empty when the list ends —
/// Linear paginates with `first`/`after` cursors via `pageInfo`.
#[derive(Debug)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub next_cursor: String,
}

/// Fields `update_issue` can patch; `None` fields are not sent —
/// an untouched field keeps its current value.
#[derive(Debug, Default)]
pub struct IssueUpdate {
    pub title: Option<String>,
    pub description: Option<String>,
    pub state_id: Option<String>,
    pub assignee_id: Option<String>,
    pub label_ids: Option<Vec<String>>,
    pub priority: Option<u8>,
}

/// Filters accepted by `list_issues`; `None` fields are omitted from
/// the GraphQL `filter` object.
#[derive(Debug, Default)]
pub struct IssueFilter {
    pub team_key: Option<String>,
    pub state_name: Option<String>,
    pub label_name: Option<String>,
    pub assignee_name: Option<String>,
}

const ISSUE_FIELDS: &str = "id identifier title description state{name} \
    assignee{displayName} team{key name} labels{nodes{name}} priority url \
    createdAt updatedAt";

impl LinearClient {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            http: reqwest::blocking::Client::builder()
                .user_agent("tidyagent-linear/0.1")
                .build()
                .expect("reqwest client"),
            token: token.into(),
            base: api_base(),
        }
    }

    /// Constructor with an explicit API base — for tests and for a
    /// future self-hosted gateway.
    pub fn with_base(token: impl Into<String>, base: impl Into<String>) -> Self {
        let mut c = Self::new(token);
        c.base = base.into();
        c
    }

    /// Reads `LINEAR_API_KEY` from the environment — populated by
    /// `r-swarm-auth run --env LINEAR_API_KEY=<logical>` at launch.
    /// This crate never touches a credential store itself.
    pub fn from_env() -> Result<Self, LinearError> {
        let token = std::env::var("LINEAR_API_KEY").map_err(|_| LinearError::TokenMissing)?;
        Ok(Self::new(token))
    }

    /// Linear quirk: GraphQL answers HTTP 200 with an `errors` array.
    /// Check `errors` before trusting `data`.
    fn query(&self, query: &str, variables: &Value) -> Result<Value, LinearError> {
        let resp = self
            .http
            .post(format!("{}/graphql", self.base))
            // Personal API keys ride the Authorization header verbatim —
            // no Bearer prefix (that form is for OAuth tokens).
            .header("authorization", &self.token)
            .json(&json!({"query": query, "variables": variables}))
            .send()?;

        if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after_secs = resp
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(30);
            return Err(LinearError::RateLimited { retry_after_secs });
        }

        let value: Value = resp.error_for_status()?.json()?;
        if let Some(errors) = value.get("errors").and_then(Value::as_array)
            && let Some(first) = errors.first()
        {
            let code = first
                .pointer("/extensions/code")
                .and_then(Value::as_str)
                .or_else(|| first.get("message").and_then(Value::as_str))
                .unwrap_or("unknown")
                .to_string();
            return Err(LinearError::Api { code });
        }
        Ok(value["data"].clone())
    }

    /// `viewer` — proves the key and names the user and organization.
    pub fn check_access(&self) -> Result<Viewer, LinearError> {
        let data = self.query(
            "query { viewer { id name email organization { name urlKey } } }",
            &json!({}),
        )?;
        Ok(serde_json::from_value(data["viewer"].clone())?)
    }

    /// `issues` — one page, filtered. `IssueFilter` fields map onto
    /// Linear's `filter` argument; absent fields are not sent.
    pub fn list_issues(
        &self,
        filter: &IssueFilter,
        limit: u32,
        cursor: &str,
    ) -> Result<Page<Issue>, LinearError> {
        let mut f = json!({});
        if let Some(k) = &filter.team_key {
            f["team"] = json!({"key": {"eq": k}});
        }
        if let Some(s) = &filter.state_name {
            f["state"] = json!({"name": {"eqIgnoreCase": s}});
        }
        if let Some(l) = &filter.label_name {
            f["labels"] = json!({"name": {"eqIgnoreCase": l}});
        }
        if let Some(a) = &filter.assignee_name {
            f["assignee"] = json!({"displayName": {"eqIgnoreCase": a}});
        }
        let q = format!(
            "query($first:Int,$after:String,$filter:IssueFilter) {{ \
                issues(first:$first,after:$after,filter:$filter) {{ \
                    nodes {{ {ISSUE_FIELDS} }} \
                    pageInfo {{ hasNextPage endCursor }} \
                }} \
            }}"
        );
        let data = self.query(
            &q,
            &json!({
                "first": limit,
                "after": if cursor.is_empty() { Value::Null } else { json!(cursor) },
                "filter": f,
            }),
        )?;
        let conn = &data["issues"];
        Ok(Page {
            items: serde_json::from_value(conn["nodes"].clone()).unwrap_or_default(),
            next_cursor: match conn
                .pointer("/pageInfo/hasNextPage")
                .and_then(Value::as_bool)
            {
                Some(true) => conn
                    .pointer("/pageInfo/endCursor")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                _ => String::new(),
            },
        })
    }

    /// `issue` — one issue by identifier (`NEX-123`) or UUID.
    pub fn read_issue(&self, id: &str) -> Result<Issue, LinearError> {
        let q = format!("query($id:String!) {{ issue(id:$id) {{ {ISSUE_FIELDS} }} }}");
        let data = self.query(&q, &json!({"id": id}))?;
        if data["issue"].is_null() {
            return Err(LinearError::Api {
                code: "NOT_FOUND".to_string(),
            });
        }
        Ok(serde_json::from_value(data["issue"].clone())?)
    }

    /// `issue.comments` — the discussion on one issue, oldest first.
    pub fn read_comments(&self, id: &str, limit: u32) -> Result<Vec<Comment>, LinearError> {
        let data = self.query(
            "query($id:String!,$first:Int) { \
                issue(id:$id) { comments(first:$first) { nodes { \
                    id body user{displayName} createdAt \
                } } } \
            }",
            &json!({"id": id, "first": limit}),
        )?;
        if data["issue"].is_null() {
            return Err(LinearError::Api {
                code: "NOT_FOUND".to_string(),
            });
        }
        Ok(serde_json::from_value(
            data["issue"]["comments"]["nodes"].clone(),
        )?)
    }

    /// `issueCreate` — files a new issue; returns identifier + url.
    pub fn write_issue(
        &self,
        team_id: &str,
        title: &str,
        description: Option<&str>,
        priority: Option<u8>,
    ) -> Result<Issue, LinearError> {
        let mut input = json!({"teamId": team_id, "title": title});
        if let Some(d) = description {
            input["description"] = json!(d);
        }
        if let Some(p) = priority {
            input["priority"] = json!(p);
        }
        let q = format!(
            "mutation($input:IssueCreateInput!) {{ \
                issueCreate(input:$input) {{ success issue {{ {ISSUE_FIELDS} }} }} \
            }}"
        );
        let data = self.query(&q, &json!({"input": input}))?;
        Ok(serde_json::from_value(
            data["issueCreate"]["issue"].clone(),
        )?)
    }

    /// `issueUpdate` — patches fields on an existing issue.
    /// Only `Some` fields are sent.
    pub fn update_issue(&self, id: &str, patch: &IssueUpdate) -> Result<Issue, LinearError> {
        let mut input = json!({});
        if let Some(v) = &patch.title {
            input["title"] = json!(v);
        }
        if let Some(v) = &patch.description {
            input["description"] = json!(v);
        }
        if let Some(v) = &patch.state_id {
            input["stateId"] = json!(v);
        }
        if let Some(v) = &patch.assignee_id {
            input["assigneeId"] = json!(v);
        }
        if let Some(v) = &patch.label_ids {
            input["labelIds"] = json!(v);
        }
        if let Some(v) = patch.priority {
            input["priority"] = json!(v);
        }
        let q = format!(
            "mutation($id:String!,$input:IssueUpdateInput!) {{ \
                issueUpdate(id:$id,input:$input) {{ success issue {{ {ISSUE_FIELDS} }} }} \
            }}"
        );
        let data = self.query(&q, &json!({"id": id, "input": input}))?;
        Ok(serde_json::from_value(
            data["issueUpdate"]["issue"].clone(),
        )?)
    }

    /// `commentCreate` — appends a comment to an issue; returns its id.
    pub fn write_comment(&self, issue_id: &str, body: &str) -> Result<String, LinearError> {
        let data = self.query(
            "mutation($input:CommentCreateInput!) { \
                commentCreate(input:$input) { success comment { id } } \
            }",
            &json!({"input": {"issueId": issue_id, "body": body}}),
        )?;
        Ok(data["commentCreate"]["comment"]["id"]
            .as_str()
            .unwrap_or_default()
            .to_string())
    }

    /// `team.states` — the workflow-state vocabulary for one team.
    /// State names are team-scoped in Linear; mutations take `id`.
    pub fn list_statuses(&self, team_id: &str) -> Result<Vec<VocabItem>, LinearError> {
        let data = self.query(
            "query($id:String!) { team(id:$id) { states { nodes { id name position } } } }",
            &json!({"id": team_id}),
        )?;
        if data["team"].is_null() {
            return Err(LinearError::Api {
                code: "NOT_FOUND".to_string(),
            });
        }
        Ok(serde_json::from_value(
            data["team"]["states"]["nodes"].clone(),
        )?)
    }

    /// `team.labels` — the label vocabulary for one team.
    /// Mutations take `id`.
    pub fn list_labels(&self, team_id: &str) -> Result<Vec<VocabItem>, LinearError> {
        let data = self.query(
            "query($id:String!) { team(id:$id) { labels { nodes { id name } } } }",
            &json!({"id": team_id}),
        )?;
        if data["team"].is_null() {
            return Err(LinearError::Api {
                code: "NOT_FOUND".to_string(),
            });
        }
        Ok(serde_json::from_value(
            data["team"]["labels"]["nodes"].clone(),
        )?)
    }

    /// `teams` — resolves a team key (`NEX`) or UUID to a `Team`.
    /// Recipes that take `--team` accept either form; mutations need
    /// the UUID, which this resolves.
    pub fn resolve_team(&self, key: &str) -> Result<Team, LinearError> {
        let data = self.query("query { teams { nodes { id key name } } }", &json!({}))?;
        let nodes: Vec<Team> = serde_json::from_value(data["teams"]["nodes"].clone())?;
        nodes
            .into_iter()
            .find(|t| t.key.eq_ignore_ascii_case(key) || t.id == key)
            .ok_or_else(|| LinearError::Api {
                code: "NOT_FOUND".to_string(),
            })
    }
}

impl From<serde_json::Error> for LinearError {
    fn from(e: serde_json::Error) -> Self {
        Self::Api {
            code: format!("unparseable_response: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    /// Minimal stub GraphQL endpoint: one thread, serves each queued
    /// response to whichever request arrives. Asserts the key rides
    /// the Authorization header.
    struct Stub {
        base: String,
        seen: mpsc::Receiver<String>,
    }

    /// One canned response: (body-contains, status, extra headers, body).
    type Route = (
        &'static str,
        u16,
        Vec<(&'static str, &'static str)>,
        &'static str,
    );

    impl Stub {
        /// `routes` — served in request order.
        fn start(routes: Vec<Route>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", listener.local_addr().unwrap());
            let (tx, seen) = mpsc::channel();
            std::thread::spawn(move || {
                for (needle, status, headers, body) in routes {
                    let (stream, _) = listener.accept().unwrap();
                    let mut reader = BufReader::new(stream);
                    let mut request = String::new();
                    let mut content_length = 0usize;
                    loop {
                        let mut line = String::new();
                        reader.read_line(&mut line).unwrap();
                        let l = line.trim().to_string();
                        if l.is_empty() {
                            break;
                        }
                        if let Some(v) = l.to_ascii_lowercase().strip_prefix("content-length: ") {
                            content_length = v.trim().parse().unwrap_or(0);
                        }
                        request.push_str(&l);
                        request.push(' ');
                    }
                    let mut buf = vec![0u8; content_length];
                    reader.read_exact(&mut buf).unwrap();
                    request.push_str(&String::from_utf8_lossy(&buf));
                    assert!(
                        request.contains("/graphql"),
                        "stub expected /graphql, got request: {request}"
                    );
                    assert!(
                        request.contains(needle),
                        "stub expected body containing *{needle}, got: {request}"
                    );
                    tx.send(request).unwrap();
                    let mut stream = reader.into_inner();
                    let status_text = match status {
                        200 => "OK",
                        429 => "Too Many Requests",
                        _ => "Error",
                    };
                    let mut resp = format!(
                        "HTTP/1.1 {status} {status_text}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n",
                        body.len()
                    );
                    for (k, v) in headers {
                        resp.push_str(&format!("{k}: {v}\r\n"));
                    }
                    resp.push_str("\r\n");
                    resp.push_str(body);
                    stream.write_all(resp.as_bytes()).unwrap();
                }
            });
            Self { base, seen }
        }
    }

    #[test]
    fn check_access_parses_viewer() {
        let stub = Stub::start(vec![(
            "viewer",
            200,
            vec![],
            r#"{"data":{"viewer":{"id":"u1","name":"Rudy","email":"r@example.com","organization":{"name":"Next Shift","urlKey":"nextshift"}}}}"#,
        )]);
        let client = LinearClient::with_base("lin_api_test", &stub.base);
        let v = client.check_access().unwrap();
        assert_eq!(v.name, "Rudy");
        assert_eq!(v.organization.unwrap().url_key, "nextshift");
        let req = stub.seen.recv().unwrap();
        // API key rides verbatim — no Bearer prefix.
        assert!(req.contains("authorization: lin_api_test"), "{req}");
    }

    #[test]
    fn graphql_errors_inside_200_are_api_errors() {
        let stub = Stub::start(vec![(
            "issue",
            200,
            vec![],
            r#"{"errors":[{"message":"Entity not found","extensions":{"code":"NOT_FOUND"}}]}"#,
        )]);
        let client = LinearClient::with_base("lin_api_test", &stub.base);
        let err = client.read_issue("NEX-999").unwrap_err();
        assert_eq!(err.code(), "tidy-linear/api");
        assert_eq!(err.group(), "fix_the_input");
        assert!(err.to_string().contains("NOT_FOUND"));
    }

    #[test]
    fn rate_limit_reads_retry_after() {
        let stub = Stub::start(vec![("issues", 429, vec![("retry-after", "11")], "{}")]);
        let client = LinearClient::with_base("lin_api_test", &stub.base);
        match client.list_issues(&IssueFilter::default(), 10, "") {
            Err(LinearError::RateLimited { retry_after_secs }) => {
                assert_eq!(retry_after_secs, 11)
            }
            other => panic!("expected RateLimited, got {other:?}"),
        }
    }

    #[test]
    fn issues_page_carries_cursor_and_filter() {
        let stub = Stub::start(vec![(
            "issues",
            200,
            vec![],
            r#"{"data":{"issues":{"nodes":[{"id":"i1","identifier":"NEX-1","title":"first"}],"pageInfo":{"hasNextPage":true,"endCursor":"cur1"}}}}"#,
        )]);
        let client = LinearClient::with_base("lin_api_test", &stub.base);
        let page = client
            .list_issues(
                &IssueFilter {
                    team_key: Some("NEX".into()),
                    ..Default::default()
                },
                10,
                "",
            )
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].identifier, "NEX-1");
        assert_eq!(page.next_cursor, "cur1");
        let req = stub.seen.recv().unwrap();
        assert!(req.contains("eq"), "{req}");
        assert!(req.contains("NEX"), "{req}");
    }

    #[test]
    fn write_issue_returns_identifier() {
        let stub = Stub::start(vec![(
            "issueCreate",
            200,
            vec![],
            r#"{"data":{"issueCreate":{"success":true,"issue":{"id":"i2","identifier":"NEX-2","title":"t","url":"https://linear.app/x/NEX-2"}}}}"#,
        )]);
        let client = LinearClient::with_base("lin_api_test", &stub.base);
        let i = client.write_issue("team-uuid", "t", None, None).unwrap();
        assert_eq!(i.identifier, "NEX-2");
        let req = stub.seen.recv().unwrap();
        assert!(req.contains("team-uuid"), "{req}");
    }

    #[test]
    fn missing_token_is_namespaced() {
        let e = LinearError::TokenMissing;
        assert_eq!(e.code(), "tidy-linear/token_missing");
        assert_eq!(e.group(), "ask_for_permission");
    }
}
