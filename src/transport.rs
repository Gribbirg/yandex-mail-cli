use crate::{error::AppError, request::Request};
use reqwest::{
    Method, StatusCode,
    blocking::{Client, ClientBuilder},
    header::{ACCEPT, AUTHORIZATION, HeaderValue},
    redirect::Policy,
};
use serde_json::{Value, json};
use std::{env, time::Duration};

const API: &str = "https://cloud-api.yandex.net";

pub(crate) fn send(request: &Request, token_var: &str) -> Result<Value, AppError> {
    let token = env::var(token_var).unwrap_or_default();
    if token.is_empty() || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(AppError::Transport(format!(
            "set {token_var} to the raw Yandex OAuth token without spaces or a prefix"
        )));
    }
    execute(request, &token, API, client().https_only(true))
}

fn client() -> ClientBuilder {
    Client::builder()
        .user_agent(concat!("ymail/", env!("CARGO_PKG_VERSION")))
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
}

fn execute(
    request: &Request,
    token: &str,
    origin: &str,
    builder: ClientBuilder,
) -> Result<Value, AppError> {
    if !request.path.starts_with("/v1/mail/") {
        return Err(AppError::Usage("invalid Mail API path".into()));
    }
    let method = Method::from_bytes(request.method.as_bytes())
        .map_err(|_| AppError::Usage("invalid HTTP method".into()))?;
    let mut auth = HeaderValue::from_str(&format!("OAuth {token}"))
        .map_err(|_| AppError::Transport("invalid OAuth token".into()))?;
    auth.set_sensitive(true);
    let mut http = builder
        .build()
        .map_err(|_| AppError::Transport("failed to initialize HTTP client".into()))?
        .request(method, format!("{origin}{}", request.path))
        .header(AUTHORIZATION, auth)
        .header(ACCEPT, "application/json");
    if !request.query.is_empty() {
        http = http.query(&request.query);
    }
    for (name, value) in &request.headers {
        http = http.header(*name, value);
    }
    if let Some(body) = &request.body {
        http = http.json(body);
    }

    // Both reqwest errors and service diagnostics can include private search terms.
    let response = http.send().map_err(|error| {
        let message = if error.is_timeout() {
            "Mail API request timed out. Check the result before repeating a change"
        } else if error.is_connect() {
            "cannot connect to Mail API. Check the network and TLS configuration"
        } else {
            "Mail API request failed. Check the result before repeating a change"
        };
        AppError::Transport(message.into())
    })?;
    let status = response.status();
    if !status.is_success() {
        let advice = match status {
            StatusCode::UNAUTHORIZED => "check the OAuth token",
            StatusCode::FORBIDDEN => "check OAuth scopes and mailbox access",
            StatusCode::TOO_MANY_REQUESTS => "rate limit reached, wait before retrying",
            _ if status.is_redirection() => "redirect refused",
            _ if status.is_server_error() => "check the result before repeating a change",
            _ => "check the request parameters and mailbox",
        };
        return Err(AppError::Transport(format!(
            "Mail API HTTP {status}: {advice}"
        )));
    }
    if status == StatusCode::NO_CONTENT {
        return Ok(json!({"status": 204}));
    }
    response.json().map_err(|_| {
        AppError::Transport(format!(
            "Mail API HTTP {status}: could not read JSON response"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Read, Write},
        net::TcpListener,
        thread,
    };

    fn exchange(status: &str, body: &str) -> (Result<Value, AppError>, String) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let reply = format!(
            "HTTP/1.1 {status}\r\nConnection: close\r\nLocation: /private\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let server = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            drop(listener);
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&socket);
            let mut wire = String::new();
            while !wire.ends_with("\r\n\r\n") {
                assert_ne!(reader.read_line(&mut wire).unwrap(), 0);
            }
            let length = wire
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                })
                .unwrap();
            let mut data = vec![0; length];
            reader.read_exact(&mut data).unwrap();
            wire.push_str(std::str::from_utf8(&data).unwrap());
            socket.write_all(reply.as_bytes()).unwrap();
            wire
        });
        let request = Request {
            method: "POST",
            path: "/v1/mail/messages".into(),
            query: vec![("q".into(), "private & +".into())],
            headers: vec![
                ("X-Org-Id", "42".into()),
                ("Idempotency-Key", "fixture".into()),
            ],
            body: Some(json!({"subject": "private"})),
        };
        let result = execute(&request, "test-secret", &origin, client().no_proxy());
        (result, server.join().unwrap())
    }

    #[test]
    fn submits_authenticated_json_and_decodes_response() {
        let (result, wire) = exchange("201 Created", r#"{"id":"123"}"#);
        assert_eq!(result.unwrap(), json!({"id":"123"}));
        assert!(wire.starts_with("POST /v1/mail/messages?q=private+%26+%2B HTTP/1.1\r\n"));
        let (headers, body) = wire.split_once("\r\n\r\n").unwrap();
        for expected in [
            "authorization: OAuth test-secret",
            "accept: application/json",
            "content-type: application/json",
            "x-org-id: 42",
            "idempotency-key: fixture",
        ] {
            assert!(headers.lines().any(|line| line == expected));
        }
        assert_eq!(body, r#"{"subject":"private"}"#);
    }

    #[test]
    fn no_content_returns_status() {
        assert_eq!(
            exchange("204 No Content", "").0.unwrap(),
            json!({"status":204})
        );
    }

    #[test]
    fn rejects_redirects_http_errors_and_invalid_json_without_echoing_data() {
        for status in ["307 Temporary Redirect", "403 Forbidden", "200 OK"] {
            let error = exchange(status, "private test-secret")
                .0
                .unwrap_err()
                .to_string();
            assert!(error.contains(status));
            for sensitive in ["private", "test-secret", "127.0.0.1", "/v1/mail"] {
                assert!(!error.contains(sensitive));
            }
        }
    }
}
