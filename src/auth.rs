use anyhow::{Result, bail, ensure};
use oauth2::{CsrfToken, PkceCodeChallenge, PkceCodeVerifier};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use url::Url;

pub const REDIRECT: &str = "http://localhost:43829/callback";
pub const CALLBACK_ADDRESS: &str = "127.0.0.1:43829";

// Deliberately no Debug implementation: credentials must not appear in logs.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Credentials {
    pub client_id: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_at: u64,
}

#[derive(Deserialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: u64,
    pub token_type: String,
}

impl Credentials {
    pub fn with_tokens(&self, tokens: Tokens, now: u64) -> Result<Self> {
        ensure!(
            tokens.token_type.eq_ignore_ascii_case("bearer")
                && !tokens.access_token.is_empty()
                && !tokens.refresh_token.is_empty()
                && tokens.expires_in > 0,
            "Todoist returned incomplete credentials. Reconnect."
        );
        Ok(Self {
            client_id: self.client_id.clone(),
            access_token: tokens.access_token,
            refresh_token: tokens.refresh_token,
            expires_at: now.saturating_add(tokens.expires_in),
        })
    }
}

pub struct Authorization {
    pub url: Url,
    state: CsrfToken,
    verifier: PkceCodeVerifier,
}

#[derive(Debug, PartialEq)]
pub enum Callback {
    Code(String),
    Denied,
}

impl Authorization {
    pub fn new(client_id: &str, redirect: &str) -> Result<Self> {
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let state = CsrfToken::new_random();
        let mut url = Url::parse("https://app.todoist.com/oauth/authorize")?;
        url.query_pairs_mut().extend_pairs([
            ("client_id", client_id),
            ("redirect_uri", redirect),
            ("response_type", "code"),
            ("scope", "data:read_write"),
            ("state", state.secret()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ]);
        Ok(Self {
            url,
            state,
            verifier,
        })
    }

    pub fn verifier(&self) -> &str {
        self.verifier.secret()
    }

    pub fn callback(&self, path: &str) -> Result<Callback> {
        ensure!(path.starts_with("/callback?"), "Unexpected callback path.");
        let url = Url::parse(&format!("http://localhost{path}"))?;
        ensure!(url.path() == "/callback", "Unexpected callback path.");
        let mut params = HashMap::new();
        for (key, value) in url.query_pairs() {
            ensure!(
                params
                    .insert(key.into_owned(), value.into_owned())
                    .is_none(),
                "Ambiguous authorization callback."
            );
        }
        let state = params.get("state").map(String::as_str).unwrap_or_default();
        ensure!(
            constant_time_eq::constant_time_eq(state.as_bytes(), self.state.secret().as_bytes()),
            "Authorization callback state did not match."
        );
        if params.contains_key("error") {
            return Ok(Callback::Denied);
        }
        match params.remove("code") {
            Some(code) if !code.is_empty() => Ok(Callback::Code(code)),
            _ => bail!("The authorization callback did not contain a code."),
        }
    }
}

pub trait Secrets: Send {
    fn load(&self) -> Result<Option<Credentials>>;
    fn save(&self, credentials: &Credentials) -> Result<()>;
    fn clear(&self) -> Result<()>;
}

pub struct Keyring;

impl Keyring {
    fn entry() -> Result<keyring::Entry> {
        keyring::Entry::new("io.albibenni.ExpressTodo", "todoist-oauth")
            .map_err(|_| anyhow::anyhow!("Could not open the desktop keyring."))
    }
}

impl Secrets for Keyring {
    fn load(&self) -> Result<Option<Credentials>> {
        match Self::entry()?.get_password() {
            Ok(value) => Ok(Some(serde_json::from_str(&value).map_err(|_| {
                anyhow::anyhow!(
                    "Stored credentials are invalid. Forget the connection and reconnect."
                )
            })?)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => bail!("Cannot read the desktop keyring. Unlock it and retry."),
        }
    }

    fn save(&self, credentials: &Credentials) -> Result<()> {
        Self::entry()?
            .set_password(&serde_json::to_string(credentials)?)
            .map_err(|_| {
                anyhow::anyhow!(
                    "Cannot save credentials in the desktop keyring. Unlock it and retry."
                )
            })
    }

    fn clear(&self) -> Result<()> {
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => bail!("Cannot remove credentials from the desktop keyring."),
        }
    }
}
