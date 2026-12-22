/// `POST /api/actions/cleanup-apply`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CleanupApplyAction {
    /// The thing an action is about, by its id: the title or episode a player's progress
    /// is on or a subtitle is flagged on, by the identifier the shelf lists it under, the
    /// title a member asks for, by the identifier their search listed it under, the wake a
    /// phone confirms, or the cleanup plan the operator applies, by the id drawing it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CleanupApplyAction {
    const NAME: &str = "cleanup-apply";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/cleanup-plan`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CleanupPlanAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CleanupPlanAction {
    const NAME: &str = "cleanup-plan";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/cleanup-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CleanupProveAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for CleanupProveAction {
    const NAME: &str = "cleanup-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/companion-certificate`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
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

impl std::fmt::Debug for CompanionCertificateAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CompanionCertificateAction")
            .field("offer", &self.offer)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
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
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ConfigSetAction {
    /// Whether anything still downloading is let finish before the stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait: Option<bool>,
    /// The configuration key to change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// What to change the key to, or the value a secret is entered with, written as
    /// exactly itself and never where it is debugged.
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

impl std::fmt::Debug for ConfigSetAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConfigSetAction")
            .field("wait", &self.wait)
            .field("key", &self.key)
            .field("confirm", &self.confirm)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/credentials-grant`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct CredentialsGrantAction {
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

impl crate::Action for CredentialsGrantAction {
    const NAME: &str = "credentials-grant";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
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
