/// `GET /api/metrics/dashboards/{name}`, answered with `metrics-dashboard`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct MetricsDashboardsNameRead {
    /// The `name` segment of the path.
    pub name: String,
    /// The `range` parameter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
}

impl crate::Answer for super::MetricsDashboard {
    const TAGGED: bool = false;
}

impl crate::Read for MetricsDashboardsNameRead {
    type Answer = super::MetricsDashboard;
    const PATH: &str = "/api/metrics/dashboards/{name}";
    const SEGMENTS: &[&str] = &["name"];
    const KINDS: &[&str] = &["metrics-dashboard"];
}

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
