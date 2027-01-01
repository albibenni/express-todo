use anyhow::Result;
use express_todo::{
    api::{Api, Http, HttpRequest, HttpResponse},
    auth::{Credentials, Secrets},
    domain::TaskDraft,
};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

#[derive(Clone, Default)]
struct Store(Arc<Mutex<Option<Credentials>>>);
impl Secrets for Store {
    fn load(&self) -> Result<Option<Credentials>> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn save(&self, value: &Credentials) -> Result<()> {
        *self.0.lock().unwrap() = Some(value.clone());
        Ok(())
    }
    fn clear(&self) -> Result<()> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}
#[derive(Clone, Default)]
struct FakeHttp {
    responses: Arc<Mutex<VecDeque<HttpResponse>>>,
    requests: Arc<Mutex<Vec<HttpRequest>>>,
}
impl Http for FakeHttp {
    fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
        self.requests.lock().unwrap().push(request);
        Ok(self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected HTTP request"))
    }
}
fn fixture(responses: Vec<(u16, Value)>) -> (Api<FakeHttp, Store>, FakeHttp, Store) {
    let http = FakeHttp::default();
    http.responses.lock().unwrap().extend(
        responses
            .into_iter()
            .map(|(status, body)| HttpResponse { status, body }),
    );
    let store = Store::default();
    store
        .save(&Credentials {
            client_id: "public".into(),
            access_token: "old".into(),
            refresh_token: "refresh".into(),
            expires_at: 5000,
        })
        .unwrap();
    (
        Api::new(http.clone(), store.clone(), || 100).unwrap(),
        http,
        store,
    )
}

#[test]
fn follows_all_pages_and_searches_titles_as_literal_text() {
    let (mut api, http, _) = fixture(vec![
        (
            200,
            json!({"results": [{"id":"a", "content":"Read A | B", "project_id":"inbox", "due":null}], "next_cursor":"a b"}),
        ),
        (
            200,
            json!({"results": [{"id":"b", "content":"Unrelated", "project_id":"inbox", "due":null}], "next_cursor":null}),
        ),
    ]);
    assert_eq!(api.matching("a | b").unwrap()[0].id, "a");
    let requests = http.requests.lock().unwrap();
    assert!(requests[1].url.ends_with("/tasks?cursor=a+b"));
    assert!(requests.iter().all(|r| !r.url.contains("filter")));
}

#[test]
fn refreshes_once_after_401_and_keeps_the_creation_request_id() {
    let (mut api, http, store) = fixture(vec![
        (401, json!({})),
        (
            200,
            json!({"access_token":"fresh", "refresh_token":"rotated", "expires_in":3600, "token_type":"Bearer"}),
        ),
        (200, json!({"id":"created"})),
    ]);
    let task = TaskDraft {
        title: "Review".into(),
        priority: 4,
        ..Default::default()
    }
    .validate()
    .unwrap();
    api.add(&task, "stable-id").unwrap();
    assert_eq!(store.load().unwrap().unwrap().refresh_token, "rotated");
    let requests = http.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[0].header("X-Request-Id"), Some("stable-id"));
    assert_eq!(requests[2].header("X-Request-Id"), Some("stable-id"));
    assert_eq!(requests[2].header("Authorization"), Some("Bearer fresh"));
    assert!(
        requests[1]
            .form
            .iter()
            .all(|(key, _)| key != "client_secret")
    );
}

#[test]
fn does_not_retry_rate_limits_or_looping_pagination() {
    let (mut api, http, _) = fixture(vec![(429, json!({}))]);
    assert!(api.projects().unwrap_err().to_string().contains("429"));
    assert_eq!(http.requests.lock().unwrap().len(), 1);
    let page = json!({"results":[], "next_cursor":"same"});
    let (mut api, _, _) = fixture(vec![(200, page.clone()), (200, page)]);
    assert!(api.projects().unwrap_err().to_string().contains("cursor"));
}
