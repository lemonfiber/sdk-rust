/// `POST /api/actions/forget`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct ForgetAction {
    /// Whether a cost the action would incur was agreed to in advance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
    /// The listing of everything lemonfiber keeps, as it named itself, that is agreed to be
    /// removed though Docker does not say whether a service still runs. An answer of its own that
    /// no other stands for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unseen: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for ForgetAction {
    const NAME: &str = "forget";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["confirm"];
}
