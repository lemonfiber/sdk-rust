/// `POST /api/actions/logs-export`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct LogsExportAction {
    /// The forms to act on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// The services to act on, leaving the rest of the form alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub services: Option<Vec<String>>,
    /// How many of each service's latest log lines to read, as `GET /api/logs` reads them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<u32>,
    /// The least severity a log line declares to be kept: one of the words a log line's
    /// severity is shown as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// Text a log line contains, regardless of case, to be kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for LogsExportAction {
    const NAME: &str = "logs-export";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}
