/// `GET /api/checks`, answered with `doctor`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ChecksRead {
    /// The `only` parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only: Option<String>,
}

impl crate::Answer for super::DoctorReport {
    const TAGGED: bool = false;
}

impl crate::Read for ChecksRead {
    type Answer = super::DoctorReport;
    const PATH: &str = "/api/checks";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["doctor"];
}

/// `GET /api/channels`, answered with `channels`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ChannelsRead {
    /// The `member` parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member: Option<String>,
}

impl crate::Answer for super::ChannelsReport {
    const TAGGED: bool = false;
}

impl crate::Read for ChannelsRead {
    type Answer = super::ChannelsReport;
    const PATH: &str = "/api/channels";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["channels"];
}

/// `GET /api/cross-seed`, answered with `cross-seed`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CrossSeedRead {}

impl crate::Answer for super::CrossSeedReport {
    const TAGGED: bool = false;
}

impl crate::Read for CrossSeedRead {
    type Answer = super::CrossSeedReport;
    const PATH: &str = "/api/cross-seed";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["cross-seed"];
}

/// `GET /api/cleanup`, answered with `cleanup`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CleanupRead {}

impl crate::Answer for super::CleanupReport {
    const TAGGED: bool = false;
}

impl crate::Read for CleanupRead {
    type Answer = super::CleanupReport;
    const PATH: &str = "/api/cleanup";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["cleanup"];
}

/// `GET /api/copying`, answered with `copying`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CopyingRead {}

impl crate::Answer for super::CopyingReport {
    const TAGGED: bool = false;
}

impl crate::Read for CopyingRead {
    type Answer = super::CopyingReport;
    const PATH: &str = "/api/copying";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["copying"];
}

/// `GET /api/config`, answered with `config`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ConfigRead {
    /// The `key` parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

impl crate::Answer for super::ConfigReport {
    const TAGGED: bool = false;
}

impl crate::Read for ConfigRead {
    type Answer = super::ConfigReport;
    const PATH: &str = "/api/config";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["config"];
}

/// `GET /api/catalogue`, answered with `catalogue`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CatalogueRead {}

impl crate::Answer for super::CatalogueReport {
    const TAGGED: bool = false;
}

impl crate::Read for CatalogueRead {
    type Answer = super::CatalogueReport;
    const PATH: &str = "/api/catalogue";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["catalogue"];
}

/// `GET /api/clients`, answered with `clients`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ClientsRead {}

impl crate::Answer for super::Guidance {
    const TAGGED: bool = false;
}

impl crate::Read for ClientsRead {
    type Answer = super::Guidance;
    const PATH: &str = "/api/clients";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["clients"];
}

/// `GET /api/credentials`, answered with `credentials`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CredentialsRead {}

impl crate::Answer for super::Inventory {
    const TAGGED: bool = false;
}

impl crate::Read for CredentialsRead {
    type Answer = super::Inventory;
    const PATH: &str = "/api/credentials";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["credentials"];
}
