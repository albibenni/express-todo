use express_todo::api::{Http, HttpRequest, ReqwestHttp};
use serde_json::json;
use tiny_http::{Header, Response, Server};

#[test]
fn sends_real_json_requests_with_authorization_and_idempotency_headers() {
    let server = Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/tasks", server.server_addr());
    let worker = std::thread::spawn(move || {
        let mut request = server.recv().unwrap();
        assert_eq!(request.method().as_str(), "POST");
        assert!(
            request
                .headers()
                .iter()
                .any(|header| header.field.equiv("Authorization")
                    && header.value.as_str() == "Bearer fixture")
        );
        assert!(
            request
                .headers()
                .iter()
                .any(|header| header.field.equiv("X-Request-Id")
                    && header.value.as_str() == "request-id")
        );
        let mut body = String::new();
        request.as_reader().read_to_string(&mut body).unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body).unwrap(),
            json!({"content":"Review"})
        );
        request
            .respond(
                Response::from_string(r#"{"id":"created"}"#)
                    .with_header(Header::from_bytes("Content-Type", "application/json").unwrap()),
            )
            .unwrap();
    });
    let response = ReqwestHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: "POST",
            url,
            json: Some(json!({"content":"Review"})),
            form: vec![],
            headers: vec![
                ("Authorization".into(), "Bearer fixture".into()),
                ("X-Request-Id".into(), "request-id".into()),
            ],
        })
        .unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.body["id"], "created");
    worker.join().unwrap();
}

#[test]
fn refuses_to_follow_redirects_with_credentials() {
    let server = Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/redirect", server.server_addr());
    let worker = std::thread::spawn(move || {
        server
            .recv()
            .unwrap()
            .respond(Response::empty(302).with_header(
                Header::from_bytes("Location", "http://127.0.0.1:9/unwanted").unwrap(),
            ))
            .unwrap();
    });
    let response = ReqwestHttp::new()
        .unwrap()
        .send(HttpRequest {
            method: "GET",
            url,
            json: None,
            form: vec![],
            headers: vec![("Authorization".into(), "Bearer fixture".into())],
        })
        .unwrap();
    assert_eq!(response.status, 302);
    worker.join().unwrap();
}
