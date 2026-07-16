use crate::error::{AppError, AppResult};

/// Google OAuth2 token exchange/refresh helper.
///
/// `token_base` is overridable via [`GoogleOAuth::with_token_base`] so tests can
/// point it at a mock server (Phase 3 wiring uses that constructor too).
pub struct GoogleOAuth {
    client_id: String,
    client_secret: String,
    token_base: String,
    client: reqwest::Client,
}

/// A parsed OAuth token response. `refresh_token` is optional because Google
/// commonly omits it on refresh responses.
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub expires_in: i64,
}

impl GoogleOAuth {
    pub fn new(id: String, secret: String) -> Self {
        Self::with_token_base(id, secret, "https://oauth2.googleapis.com".into())
    }

    /// Override `token_base` for testing/mock (Phase 3 uses this constructor).
    pub fn with_token_base(id: String, secret: String, token_base: String) -> Self {
        Self {
            client_id: id,
            client_secret: secret,
            token_base: token_base.trim_end_matches('/').to_string(),
            client: reqwest::Client::new(),
        }
    }

    /// POST form params to `{token_base}/token` and parse the JSON token
    /// response. Any transport, non-2xx, or parse failure → [`AppError::Network`].
    async fn post_token(&self, params: &[(&str, &str)]) -> AppResult<TokenSet> {
        let resp = self
            .client
            .post(format!("{}/token", self.token_base))
            .form(params)
            .send()
            .await
            .map_err(crate::connectors::net_err)?;
        if !resp.status().is_success() {
            let status = resp.status();
            // Google returns actionable JSON on failure (e.g. {"error":"invalid_grant"}).
            // Capture a truncated body snippet for diagnosability; guard the read.
            let body = resp.text().await.unwrap_or_default();
            let snippet: String = body.chars().take(200).collect();
            return Err(AppError::Network(format!(
                "google oauth {} on /token: {}",
                status, snippet
            )));
        }
        let v: serde_json::Value = resp
            .json()
            .await
            .map_err(crate::connectors::net_err)?;
        let access_token = v["access_token"]
            .as_str()
            .ok_or_else(|| AppError::Network("google oauth: missing access_token".into()))?
            .to_string();
        Ok(TokenSet {
            access_token,
            refresh_token: v["refresh_token"].as_str().map(|s| s.to_string()),
            expires_in: v["expires_in"].as_i64().unwrap_or(0),
        })
    }

    /// Exchange an authorization `code` (from the loopback redirect) for tokens.
    pub async fn exchange_code(&self, code: &str, redirect_uri: &str) -> AppResult<TokenSet> {
        self.post_token(&[
            ("code", code),
            ("client_id", &self.client_id),
            ("client_secret", &self.client_secret),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .await
    }

    /// Refresh an access token. Google often does NOT return a new
    /// `refresh_token`, so [`TokenSet::refresh_token`] may be `None`.
    pub async fn refresh(&self, refresh_token: &str) -> AppResult<TokenSet> {
        self.post_token(&[
            ("refresh_token", refresh_token),
            ("client_id", &self.client_id),
            ("client_secret", &self.client_secret),
            ("grant_type", "refresh_token"),
        ])
        .await
    }
}

/// Max time to wait for the browser to redirect back to the loopback listener
/// before giving up (avoids hanging forever if the user abandons consent).
const LOOPBACK_TIMEOUT_SECS: u64 = 120;

/// Default OAuth scopes for the interactive flow: Google Tasks + Calendar
/// (read-only).
pub const DEFAULT_SCOPES: &[&str] = &[
    "https://www.googleapis.com/auth/tasks.readonly",
    "https://www.googleapis.com/auth/calendar.readonly",
];

/// Build the Google OAuth2 authorization URL for a loopback (127.0.0.1) flow.
///
/// The caller opens this URL in a browser; the user consents and Google
/// redirects to `http://127.0.0.1:{port}?code=...`.
pub fn build_auth_url(client_id: &str, port: u16, scopes: &[&str]) -> String {
    let redirect_uri = format!("http://127.0.0.1:{}", port);
    let scope = scopes.join(" ");
    // url::form_urlencoded gives correct percent-encoding for the query.
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", &redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", &scope)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent")
        .finish();
    format!(
        "https://accounts.google.com/o/oauth2/v2/auth?{}",
        query
    )
}

/// Run the interactive loopback auth flow: build the auth URL, open it in the
/// user's browser, then block on a temporary 127.0.0.1 listener to capture the
/// `?code=...` redirect and return the authorization code.
///
/// The caller is expected to pass this code to [`GoogleOAuth::exchange_code`]
/// with `redirect_uri = http://127.0.0.1:{port}` (same port bound here).
///
/// // Manual-tested in Phase 4 — not covered by automated tests.
pub fn run_loopback_flow(client_id: &str, scopes: &[&str]) -> AppResult<(String, u16)> {
    use std::io::{Read, Write};

    // Bind port 0 → OS picks a free port; read it back for the redirect_uri.
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| AppError::Network(format!("loopback bind failed: {}", e)))?;
    let port = listener
        .local_addr()
        .map_err(|e| AppError::Network(e.to_string()))?
        .port();

    let auth_url = build_auth_url(client_id, port, scopes);
    // Open in the default browser; if this fails, surface the URL so a caller
    // can present it manually rather than hanging silently.
    if let Err(e) = tauri_plugin_opener::open_url(auth_url.clone(), None::<&str>) {
        return Err(AppError::Network(format!(
            "failed to open browser ({e}); open manually: {auth_url}"
        )));
    }

    // Accept a single redirect connection, but bound the wait so an abandoned
    // consent flow can't hang the thread forever. Poll in non-blocking mode
    // with a deadline, sleeping briefly between attempts.
    listener
        .set_nonblocking(true)
        .map_err(|e| AppError::Network(e.to_string()))?;
    let deadline =
        std::time::Instant::now() + std::time::Duration::from_secs(LOOPBACK_TIMEOUT_SECS);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _)) => break stream,
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if std::time::Instant::now() >= deadline {
                    return Err(AppError::Network(
                        "loopback: timed out waiting for OAuth redirect".into(),
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => {
                return Err(AppError::Network(format!("loopback accept failed: {}", e)))
            }
        }
    };
    // Back to blocking for the read, but with a timeout so a stalled client
    // can't hang either.
    stream
        .set_nonblocking(false)
        .map_err(|e| AppError::Network(e.to_string()))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(LOOPBACK_TIMEOUT_SECS)))
        .map_err(|e| AppError::Network(e.to_string()))?;
    let mut buf = [0u8; 4096];
    let n = stream
        .read(&mut buf)
        .map_err(|e| AppError::Network(e.to_string()))?;
    let request = String::from_utf8_lossy(&buf[..n]);

    // First line looks like: `GET /?code=XYZ&scope=... HTTP/1.1`
    let target = request
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| AppError::Network("loopback: malformed request".into()))?;
    let code = target
        .split_once('?')
        .and_then(|(_, q)| {
            url::form_urlencoded::parse(q.as_bytes())
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.into_owned())
        })
        .ok_or_else(|| AppError::Network("loopback: no code in redirect".into()))?;

    // Send a minimal response so the browser tab shows a success message.
    let body = "<html><body>Authorization complete. You can close this tab.</body></html>";
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());

    Ok((code, port))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn google_oauth_refresh_parses_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "new-access",
                "expires_in": 3600
            })))
            .mount(&server)
            .await;

        let oauth = GoogleOAuth::with_token_base("id".into(), "secret".into(), server.uri());
        let tokens = oauth.refresh("some-refresh").await.unwrap();
        assert_eq!(tokens.access_token, "new-access");
        assert_eq!(tokens.refresh_token, None);
        assert_eq!(tokens.expires_in, 3600);
    }

    #[tokio::test]
    async fn google_oauth_exchange_code_parses_token() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": "acc-123",
                "refresh_token": "ref-456",
                "expires_in": 3600
            })))
            .mount(&server)
            .await;

        let oauth = GoogleOAuth::with_token_base("id".into(), "secret".into(), server.uri());
        let tokens = oauth
            .exchange_code("auth-code", "http://127.0.0.1:12345")
            .await
            .unwrap();
        assert_eq!(tokens.access_token, "acc-123");
        assert_eq!(tokens.refresh_token, Some("ref-456".to_string()));
        assert_eq!(tokens.expires_in, 3600);
    }

    #[tokio::test]
    async fn google_oauth_refresh_err_on_500() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let oauth = GoogleOAuth::with_token_base("id".into(), "secret".into(), server.uri());
        assert!(oauth.refresh("some-refresh").await.is_err());
    }
}
