/// What an automation does.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AutomationKind {
    /// Seeding what is already held to other trackers.
    #[serde(rename = "cross-seed")]
    CrossSeed,
    /// Grabbing a release from an announce line as it is announced.
    #[serde(rename = "announce")]
    Announce,
    /// Holding each curator's quality profiles to the preset chosen.
    #[serde(rename = "quality-sync")]
    QualitySync,
    /// Clearing the library of what nobody watches.
    #[serde(rename = "cleanup")]
    Cleanup,
    /// Counting what is played.
    #[serde(rename = "playback-stats")]
    PlaybackStats,
    /// Carrying the stack's metrics to a target.
    #[serde(rename = "metrics")]
    Metrics,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Each automation this stack runs, and none it does not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AutomationsReport {
    /// Each automation, by its kind, its name and its proof.
    pub automations: Vec<super::Automation>,
}

/// What an operation with no bound on it is waiting for.
///
/// A case rather than a sentence, so what an operation is waiting for is a value
/// something can be asked about. The words are built from it in one place below;
/// a phrase carried here instead would be a phrase every later surface had to
/// parse back into the fact it came from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Awaiting {
    /// Everything still coming down has finished arriving.
    #[serde(rename = "downloads")]
    Downloads,
    /// A form's images have come down the line.
    #[serde(rename = "images")]
    Images,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
