use express_todo::auth::{Authorization, Callback};

#[test]
fn authorization_uses_s256_without_a_client_secret() {
    let request = Authorization::new("public-client", "http://localhost:43829/callback").unwrap();
    let params = request
        .url
        .query_pairs()
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(params["code_challenge_method"], "S256");
    assert_eq!(params["response_type"], "code");
    assert_eq!(params["scope"], "data:read_write");
    assert!(!params.contains_key("client_secret"));
    assert_ne!(params["code_challenge"], request.verifier());
    assert_eq!(
        request
            .callback(&format!("/callback?code=ok&state={}", params["state"]))
            .unwrap(),
        Callback::Code("ok".into())
    );
}

#[test]
fn rejects_forged_and_ambiguous_callbacks_and_reports_denial() {
    let request = Authorization::new("client", "http://localhost:43829/callback").unwrap();
    let state = request
        .url
        .query_pairs()
        .find(|(k, _)| k == "state")
        .unwrap()
        .1
        .into_owned();
    for path in [
        "/callback?code=forged&state=wrong".to_owned(),
        format!("/callback?code=a&code=b&state={state}"),
        format!("/callback?code=ok&state={state}&state=wrong"),
        format!("/wrong?code=ok&state={state}"),
    ] {
        assert!(request.callback(&path).is_err());
    }
    assert_eq!(
        request
            .callback(&format!("/callback?error=access_denied&state={state}"))
            .unwrap(),
        Callback::Denied
    );
}
