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
struct Store(Arc<Mutex<StoreState>>);
#[derive(Default)]
struct StoreState {
    credentials: Option<Credentials>,
    save_failures_remaining: usize,
    save_attempts: usize,
}
impl Secrets for Store {
    fn load(&self) -> Result<Option<Credentials>> {
        Ok(self.0.lock().unwrap().credentials.clone())
    }
    fn save(&self, value: &Credentials) -> Result<()> {
        let mut state = self.0.lock().unwrap();
        state.save_attempts += 1;
        if state.save_failures_remaining > 0 {
            state.save_failures_remaining -= 1;
            anyhow::bail!("Fixture keyring unavailable");
        }
        state.credentials = Some(value.clone());
        Ok(())
    }
    fn clear(&self) -> Result<()> {
        self.0.lock().unwrap().credentials = None;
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
fn retries_saving_rotated_credentials_before_sending_another_api_request() {
    // Check persistence at the transport boundary, not just after the action.
    struct PersistedHttp {
        http: FakeHttp,
        store: Store,
    }
    impl Http for PersistedHttp {
        fn send(&self, request: HttpRequest) -> Result<HttpResponse> {
            if request.header("Authorization") == Some("Bearer fresh") {
                let saved = self.store.load()?.unwrap();
                assert_eq!(saved.access_token, "fresh");
                assert_eq!(saved.refresh_token, "rotated");
            }
            self.http.send(request)
        }
    }

    let (_, http, store) = fixture(vec![
        (401, json!({})),
        (
            200,
            json!({"access_token":"fresh", "refresh_token":"rotated", "expires_in":3600, "token_type":"Bearer"}),
        ),
        (200, json!({"id":"created"})),
    ]);
    let mut api = Api::new(
        PersistedHttp {
            http: http.clone(),
            store: store.clone(),
        },
        store.clone(),
        || 100,
    )
    .unwrap();
    store.0.lock().unwrap().save_failures_remaining = 2;
    let task = TaskDraft {
        title: "Review".into(),
        priority: 4,
        ..Default::default()
    }
    .validate()
    .unwrap();

    // The initial refresh rotates the tokens, but saving fails. Further API
    // actions must retry that save without sending requests or refreshing again.
    for expected_saves in [2, 3] {
        assert_eq!(
            api.add(&task, "stable-id").unwrap_err().to_string(),
            "Fixture keyring unavailable"
        );
        assert_eq!(store.0.lock().unwrap().save_attempts, expected_saves);
        assert_eq!(http.requests.lock().unwrap().len(), 2);
        let saved = store.load().unwrap().unwrap();
        assert_eq!(saved.access_token, "old");
        assert_eq!(saved.refresh_token, "refresh");
    }

    // Once the keyring recovers, persist the in-memory tokens and retry the add.
    api.add(&task, "stable-id").unwrap();
    assert_eq!(store.0.lock().unwrap().save_attempts, 4);
    let requests = http.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(
        requests[1]
            .form
            .iter()
            .find(|(k, _)| k == "refresh_token")
            .unwrap()
            .1,
        "refresh"
    );
    assert_eq!(requests[2].header("Authorization"), Some("Bearer fresh"));
    assert_eq!(requests[0].header("X-Request-Id"), Some("stable-id"));
    assert_eq!(requests[2].header("X-Request-Id"), Some("stable-id"));
    assert_eq!(requests[0].json, requests[2].json);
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
