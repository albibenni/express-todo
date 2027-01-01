use crate::{
    api::{Api, ReqwestHttp},
    auth::{Authorization, CALLBACK_ADDRESS, Callback, Keyring, REDIRECT},
    domain::{Label, Project, Task, TaskPayload},
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tiny_http::{Header, Method, Response, Server};

pub enum Command {
    Load,
    Connect,
    Forget,
    Matches(String),
    Add(TaskPayload, String),
}
pub enum Outcome {
    Disconnected,
    Ready {
        projects: Vec<Project>,
        labels: Vec<Label>,
    },
    Matches(Vec<Task>),
    Added,
    Forgotten,
}

pub struct Service(Api<ReqwestHttp, Keyring>);
impl Service {
    pub fn new() -> Result<Self> {
        Ok(Self(Api::new(ReqwestHttp::new()?, Keyring, || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs()
        })?))
    }

    pub fn perform(&mut self, command: Command, cancelled: &Arc<AtomicBool>) -> Result<Outcome> {
        match command {
            Command::Load => self.metadata(),
            Command::Connect => {
                self.connect(cancelled)?;
                self.metadata()
            }
            Command::Forget => {
                self.0.forget()?;
                Ok(Outcome::Forgotten)
            }
            Command::Matches(title) => Ok(Outcome::Matches(self.0.matching(&title)?)),
            Command::Add(task, id) => {
                self.0.add(&task, &id)?;
                Ok(Outcome::Added)
            }
        }
    }

    fn metadata(&mut self) -> Result<Outcome> {
        if !self.0.connected() {
            return Ok(Outcome::Disconnected);
        }
        let projects = self
            .0
            .projects()?
            .into_iter()
            .filter(|p| !p.is_inbox_project)
            .collect();
        let labels = self.0.labels()?;
        Ok(Outcome::Ready { projects, labels })
    }

    fn connect(&mut self, cancelled: &Arc<AtomicBool>) -> Result<()> {
        // Bind before registration or opening the browser: another listener must not
        // receive the authorization code. The listener exists only during this flow.
        let listener = TcpListener::bind(CALLBACK_ADDRESS).context(
            "Cannot listen on localhost:43829. Close the other app using that port and reconnect.",
        )?;
        let server = Server::from_listener(listener, None)
            .map_err(|_| anyhow::anyhow!("Cannot start the local authorization callback."))?;
        let client_id = self.0.register()?;
        let authorization = Authorization::new(&client_id, REDIRECT)?;
        ensure!(
            !cancelled.load(Ordering::Relaxed),
            "Authorization cancelled."
        );
        webbrowser::open(authorization.url.as_str()).map_err(|_| {
            anyhow::anyhow!("Cannot open your browser. Check the default browser setting.")
        })?;
        let deadline = Instant::now() + Duration::from_secs(180);
        loop {
            ensure!(
                !cancelled.load(Ordering::Relaxed),
                "Authorization cancelled."
            );
            ensure!(
                Instant::now() < deadline,
                "Authorization timed out. Click Connect Todoist to retry."
            );
            let Some(request) = server.recv_timeout(Duration::from_millis(200))? else {
                continue;
            };
            let host_ok = request.headers().iter().any(|header| {
                header.field.equiv("Host") && header.value.as_str() == "localhost:43829"
            });
            let callback = if request.method() == &Method::Get && host_ok {
                authorization.callback(request.url()).ok()
            } else {
                None
            };
            let text = match &callback {
                Some(Callback::Code(_)) => {
                    "Authorization received. Return to Express Todo to check the connection."
                }
                Some(Callback::Denied) => "Authorization declined. You can close this tab.",
                None => "Authorization callback rejected. Retry from Express Todo.",
            };
            let response = Response::from_string(text)
                .with_status_code(if callback.is_some() { 200 } else { 400 })
                .with_header(
                    Header::from_bytes("Cache-Control", "no-store").expect("static header"),
                );
            let _ = request.respond(response);
            match callback {
                Some(Callback::Code(code)) => {
                    return self.0.exchange(&code, authorization.verifier());
                }
                Some(Callback::Denied) => bail!("Todoist authorization was declined."),
                None => continue,
            }
        }
    }
}
