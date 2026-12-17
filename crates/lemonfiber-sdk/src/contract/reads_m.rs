/// `GET /api/metrics`, answered with `metrics`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct MetricsRead {}

impl crate::Answer for super::MetricsReport {
    const TAGGED: bool = false;
}

impl crate::Read for MetricsRead {
    type Answer = super::MetricsReport;
    const PATH: &str = "/api/metrics";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["metrics"];
}

/// `GET /api/migration`, answered with `migration`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct MigrationRead {}

impl crate::Answer for super::MigrationReport {
    const TAGGED: bool = false;
}

impl crate::Read for MigrationRead {
    type Answer = super::MigrationReport;
    const PATH: &str = "/api/migration";
    const SEGMENTS: &[&str] = &[];
    const KINDS: &[&str] = &["migration"];
}
