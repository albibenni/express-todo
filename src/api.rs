use crate::{
    auth::{Credentials, REDIRECT, Secrets, Tokens},
    domain::{Label, Project, Task, TaskPayload},
};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::HashSet, time::Duration};

const API: &str = "https://api.todoist.com/api/v1";
const OAUTH: &str = "https://api.todoist.com/oauth";

// Request and response types intentionally omit Debug: they may hold tokens.
pub struct HttpRequest {
    pub method: &'static str,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub json: Option<Value>,
    pub form: Vec<(String, String)>,
}
impl HttpRequest {
    fn new(method: &'static str, url: String) -> Self {
        Self {
            method,
            url,
            headers: vec![],
            json: None,
            form: vec![],
        }
    }
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}
pub struct HttpResponse {
    pub status: u16,
    pub body: Value,
}
pub trait Http: Send {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse>;
}

pub struct ReqwestHttp(reqwest::blocking::Client);
impl ReqwestHttp {
    pub fn new() -> Result<Self> {
        Ok(Self(
            reqwest::blocking::Client::builder()
                .connect_timeout(Duration::from_secs(8))
                .timeout(Duration::from_secs(25))
                .redirect(reqwest::redirect::Policy::none())
                .user_agent(concat!("express-todo/", env!("CARGO_PKG_VERSION")))
                .build()
                .context("Could not initialize the HTTPS client.")?,
        ))
    }
}
impl Http for ReqwestHttp {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
        let method = reqwest::Method::from_bytes(request.method.as_bytes())?;
        let mut builder = self.0.request(method, &request.url);
        for (key, value) in request.headers {
            builder = builder.header(&key, &value);
        }
        if let Some(body) = request.json {
            builder = builder.json(&body);
        }
        if !request.form.is_empty() {
            builder = builder.form(&request.form);
        }
        let response = builder.send().map_err(|_| anyhow::anyhow!(
            "Cannot reach Todoist. Check your network and retry. A timed-out add can be retried safely without editing the task."))?;
        let status = response.status().as_u16();
        // Never surface remote error bodies or request URLs that might contain credentials.
        let body = if (200..300).contains(&status) && status != 204 {
            response
                .json()
                .map_err(|_| anyhow::anyhow!("Todoist returned invalid JSON."))?
        } else {
            Value::Null
        };
        Ok(HttpResponse { status, body })
    }
}

pub struct Api<H: Http, S: Secrets> {
    http: H,
    secrets: S,
    credentials: Credentials,
    credentials_dirty: bool,
    clock: fn() -> u64,
}
impl<H: Http, S: Secrets> Api<H, S> {
    pub fn new(http: H, secrets: S, clock: fn() -> u64) -> Result<Self> {
        let credentials = secrets.load()?.unwrap_or_default();
        Ok(Self {
            http,
            secrets,
            credentials,
            credentials_dirty: false,
            clock,
        })
    }

    pub fn connected(&self) -> bool {
        !self.credentials.access_token.is_empty()
    }

    pub fn forget(&mut self) -> Result<()> {
        self.secrets.clear()?;
        self.credentials = Credentials::default();
        self.credentials_dirty = false;
        Ok(())
    }

    fn accepted(response: HttpResponse) -> Result<Value> {
        ensure!(
            (200..300).contains(&response.status),
            "Todoist returned HTTP {}. {}",
            response.status,
            match response.status {
                400 => "Check the task fields or reconnect if authorization failed.",
                401 | 403 => "Reconnect Todoist to renew access.",
                429 => "Rate limited. Wait before retrying.",
                _ => "Please try again later.",
            }
        );
        Ok(response.body)
    }

    pub fn register(&mut self) -> Result<String> {
        if !self.credentials.client_id.is_empty() {
            return Ok(self.credentials.client_id.clone());
        }
        let mut request = HttpRequest::new("POST", format!("{OAUTH}/register"));
        request.json = Some(json!({
            "client_name": "Express Todo", "redirect_uris": [REDIRECT],
            "scope": "data:read_write", "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"], "token_endpoint_auth_method": "none",
        }));
        let body = Self::accepted(self.http.send(request)?)?;
        let id = body["client_id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .context("Todoist did not return a client ID.")?;
        let credentials = Credentials {
            client_id: id.to_owned(),
            ..Default::default()
        };
        self.secrets.save(&credentials)?;
        self.credentials = credentials;
        self.credentials_dirty = false;
        Ok(id.to_owned())
    }

    pub fn exchange(&mut self, code: &str, verifier: &str) -> Result<()> {
        self.tokens(vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("code_verifier", verifier),
            ("redirect_uri", REDIRECT),
        ])
    }

    fn refresh(&mut self) -> Result<()> {
        ensure!(
            !self.credentials.refresh_token.is_empty(),
            "Reconnect Todoist to renew access."
        );
        let refresh_token = self.credentials.refresh_token.clone();
        self.tokens(vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", &refresh_token),
        ])
    }

    fn tokens(&mut self, fields: Vec<(&str, &str)>) -> Result<()> {
        let mut request = HttpRequest::new("POST", format!("{OAUTH}/access_token"));
        request.form = fields
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        request
            .form
            .push(("client_id".into(), self.credentials.client_id.clone()));
        let body = Self::accepted(self.http.send(request)?)?;
        let tokens: Tokens =
            serde_json::from_value(body).context("Todoist returned invalid OAuth credentials.")?;
        let credentials = self.credentials.with_tokens(tokens, (self.clock)())?;
        // Keep rotated credentials in memory even if the keyring is temporarily unavailable.
        // The next API action retries persistence before using them or refreshing again.
        self.credentials = credentials;
        self.credentials_dirty = true;
        self.persist_credentials()
    }

    fn persist_credentials(&mut self) -> Result<()> {
        if self.credentials_dirty {
            self.secrets.save(&self.credentials)?;
            self.credentials_dirty = false;
        }
        Ok(())
    }

    fn call(
        &mut self,
        method: &'static str,
        endpoint: &str,
        body: Option<Value>,
        request_id: Option<&str>,
    ) -> Result<Value> {
        ensure!(self.connected(), "Connect Todoist first.");
        self.persist_credentials()?;
        if self.credentials.expires_at <= (self.clock)().saturating_add(60) {
            self.refresh()?;
        }
        for attempt in 0..2 {
            let mut request = HttpRequest::new(method, format!("{API}{endpoint}"));
            request.json = body.clone();
            request.headers.push((
                "Authorization".into(),
                format!("Bearer {}", self.credentials.access_token),
            ));
            if let Some(id) = request_id {
                request.headers.push(("X-Request-Id".into(), id.to_owned()));
            }
            let response = self.http.send(request)?;
            if response.status == 401 && attempt == 0 {
                self.refresh()?;
                continue;
            }
            return Self::accepted(response);
        }
        bail!("Reconnect Todoist.")
    }

    fn all<T: DeserializeOwned>(&mut self, endpoint: &str) -> Result<Vec<T>> {
        #[derive(Deserialize)]
        struct Page<T> {
            results: Vec<T>,
            next_cursor: Option<String>,
        }
        let mut results = Vec::new();
        let mut cursor: Option<String> = None;
        let mut seen = HashSet::new();
        loop {
            let suffix = cursor
                .as_ref()
                .map(|cursor| {
                    format!(
                        "?{}",
                        url::form_urlencoded::Serializer::new(String::new())
                            .append_pair("cursor", cursor)
                            .finish()
                    )
                })
                .unwrap_or_default();
            let page: Page<T> = serde_json::from_value(self.call(
                "GET",
                &format!("{endpoint}{suffix}"),
                None,
                None,
            )?)
            .context("Todoist returned an unexpected page format.")?;
            results.extend(page.results);
            match page.next_cursor.filter(|c| !c.is_empty()) {
                Some(next) => {
                    ensure!(
                        seen.insert(next.clone()),
                        "Todoist repeated a pagination cursor. Retry later."
                    );
                    cursor = Some(next);
                }
                None => return Ok(results),
            }
        }
    }

    pub fn projects(&mut self) -> Result<Vec<Project>> {
        self.all("/projects")
    }
    pub fn labels(&mut self) -> Result<Vec<Label>> {
        self.all("/labels")
    }
    pub fn matching(&mut self, title: &str) -> Result<Vec<Task>> {
        ensure!(
            !title.trim().is_empty(),
            "Enter a task name before checking."
        );
        let target = title.trim().to_lowercase();
        // Literal local matching avoids injecting filter operators from arbitrary selected text.
        Ok(self
            .all::<Task>("/tasks")?
            .into_iter()
            .filter(|task| task.content.to_lowercase().contains(&target))
            .collect())
    }
    pub fn add(&mut self, task: &TaskPayload, request_id: &str) -> Result<()> {
        self.call(
            "POST",
            "/tasks",
            Some(serde_json::to_value(task)?),
            Some(request_id),
        )?;
        Ok(())
    }
}
