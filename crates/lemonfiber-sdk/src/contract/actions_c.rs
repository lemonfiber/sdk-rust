/// `POST /api/actions/companion-certificate`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CompanionCertificateAction {
    /// The operator password, given again with a yes that asks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CompanionCertificateAction {
    const NAME: &str = "companion-certificate";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/companion-pair`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CompanionPairAction {}

impl crate::Action for CompanionPairAction {
    const NAME: &str = "companion-pair";
    const REHEARSAL: bool = false;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/config-set`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct ConfigSetAction {
    /// Whether anything still downloading is let finish before the stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<bool>,
    /// The configuration key to change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What to change the key to, written as exactly itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Whether a cost the action would incur was agreed to in advance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for ConfigSetAction {
    const NAME: &str = "config-set";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["confirm"];
}

/// `POST /api/actions/credentials-revoke`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CredentialsRevokeAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin an update or a removal acts on, by the id the record of what is
    /// installed lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// The credential a grant to a third-party plugin is of, by the setting the
    /// credentials read lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CredentialsRevokeAction {
    const NAME: &str = "credentials-revoke";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/cross-seed-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CrossSeedProveAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CrossSeedProveAction {
    const NAME: &str = "cross-seed-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/cross-seed-search`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CrossSeedSearchAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CrossSeedSearchAction {
    const NAME: &str = "cross-seed-search";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}
