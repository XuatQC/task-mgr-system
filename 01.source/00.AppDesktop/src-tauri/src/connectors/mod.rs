pub mod backlog;
pub mod github;
pub mod google;
pub mod google_oauth;
pub mod normalized;

use crate::error::{AppError, AppResult};
use async_trait::async_trait;
use normalized::{NormalizedProject, NormalizedTask};

/// Trần an toàn số task lấy về mỗi nguồn/lần sync (spec mục 5).
/// Implementers of [`SourceConnector::fetch_tasks`] must self-cap at this limit.
pub(crate) const MAX_TASKS: usize = 500;

/// Default number of days ahead to fetch calendar events when the Google
/// source config omits `calendar_lookahead_days`.
const DEFAULT_CALENDAR_LOOKAHEAD_DAYS: i64 = 14;

/// Convert a `reqwest::Error` into [`AppError::Network`] with the request URL
/// stripped. reqwest's `Display` embeds the full URL — which for some sources
/// carries the credential in a query param (e.g. Backlog's `?apiKey=...`) — so
/// the raw string must never reach a stored `last_error` or the UI.
pub(crate) fn net_err(e: reqwest::Error) -> AppError {
    AppError::Network(e.without_url().to_string())
}

#[async_trait]
pub trait SourceConnector: Send + Sync {
    fn source_id(&self) -> &'static str;
    /// Verify credentials and connectivity to the source are OK.
    async fn validate(&self) -> AppResult<()>;
    /// Fetch and return normalized tasks; implementers self-cap at [`MAX_TASKS`].
    async fn fetch_tasks(&self) -> AppResult<Vec<NormalizedTask>>;
    /// Fetch the projects the user belongs to at this source, so member projects
    /// with no assigned/watched task still appear in the UI. Best-effort: sync
    /// treats a failure here as non-fatal (it must not block task sync). Default
    /// returns empty for sources without a project concept.
    async fn fetch_projects(&self) -> AppResult<Vec<NormalizedProject>> {
        Ok(vec![])
    }
}

/// Construct the appropriate [`SourceConnector`] from a decrypted config triple.
///
/// - `source`: the source id ("backlog", "github", "google").
/// - `config_json`: non-secret per-source configuration as JSON.
/// - `secret`: decrypted credential bytes (API key / token / OAuth token JSON).
pub fn build_connector(
    source: &str,
    config_json: &str,
    secret: &[u8],
) -> AppResult<Box<dyn SourceConnector>> {
    let cfg: serde_json::Value = serde_json::from_str(config_json)
        .map_err(|e| AppError::Invalid(format!("config_json: {e}")))?;
    match source {
        "backlog" => {
            let space = cfg["space_url"]
                .as_str()
                .ok_or_else(|| AppError::Invalid("config missing space_url".into()))?;
            Ok(Box::new(backlog::BacklogConnector::new(
                format!("https://{}", space),
                String::from_utf8_lossy(secret).to_string(),
            )))
        }
        "github" => Ok(Box::new(github::GitHubConnector::new(
            String::from_utf8_lossy(secret).to_string(),
        ))),
        "google" => {
            // secret = JSON {access_token, refresh_token}; token refresh handled by scheduler (Phase 3)
            let tok: serde_json::Value = serde_json::from_slice(secret)
                .map_err(|e| AppError::Invalid(format!("google secret: {e}")))?;
            let days = cfg["calendar_lookahead_days"]
                .as_i64()
                .unwrap_or(DEFAULT_CALENDAR_LOOKAHEAD_DAYS);
            let access_token = tok["access_token"]
                .as_str()
                .ok_or_else(|| AppError::Invalid("google secret missing access_token".into()))?
                .to_string();
            Ok(Box::new(google::GoogleConnector::new(access_token, days)))
        }
        _ => Err(AppError::Invalid(format!("unknown source {}", source))),
    }
}

#[cfg(test)]
mod build_connector_tests {
    use super::build_connector;

    #[test]
    fn build_connector_backlog() {
        let c = build_connector("backlog", r#"{"space_url":"example.backlog.com"}"#, b"APIKEY")
            .expect("backlog should build");
        assert_eq!(c.source_id(), "backlog");
    }

    #[test]
    fn build_connector_github() {
        let c = build_connector("github", "{}", b"ghtoken").expect("github should build");
        assert_eq!(c.source_id(), "github");
    }

    #[test]
    fn build_connector_google() {
        let c = build_connector(
            "google",
            r#"{"calendar_lookahead_days":14}"#,
            br#"{"access_token":"at","refresh_token":"rt"}"#,
        )
        .expect("google should build");
        assert_eq!(c.source_id(), "google");
    }

    #[test]
    fn build_connector_unknown_source_errors() {
        assert!(build_connector("slack", "{}", b"x").is_err());
    }

    #[test]
    fn build_connector_backlog_missing_space_url_errors() {
        assert!(build_connector("backlog", "{}", b"APIKEY").is_err());
    }

    #[test]
    fn build_connector_google_missing_access_token_errors() {
        assert!(build_connector(
            "google",
            r#"{"calendar_lookahead_days":14}"#,
            br#"{"refresh_token":"rt"}"#,
        )
        .is_err());
    }

    #[test]
    fn build_connector_invalid_config_json_errors() {
        assert!(build_connector("github", "not json", b"ghtoken").is_err());
    }

    #[test]
    fn build_connector_google_invalid_secret_json_errors() {
        assert!(build_connector("google", "{}", b"not-json").is_err());
    }
}
