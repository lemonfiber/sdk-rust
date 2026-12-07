/// How well a device is served.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Support {
    /// An official app that works. Most people, most of the time.
    #[serde(rename = "good")]
    Good,
    /// It works, with something worth knowing before starting.
    #[serde(rename = "workable")]
    Workable,
    /// Poorly served. Said plainly, with somewhere else to go.
    #[serde(rename = "poor")]
    Poor,
    /// No installation, works anywhere, and is never unavailable.
    #[serde(rename = "fallback")]
    Fallback,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What narrowing the active set moved.
///
/// Three lists rather than a before and an after, because the operator's question
/// is not "what is running now" — they can ask that — but "what did that do". The
/// middle list is the one that makes the verb worth having: it is the promise that
/// a download in flight was not interrupted to change the shape of the stack
/// around it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Switched {
    /// Left running: the new closure holds them too, so nothing here asked them to
    /// stop. Not a promise that nothing touched them — Compose recreates a container
    /// whose configuration changed — but a promise that narrowing did not.
    pub kept: Vec<String>,
    /// Started, because the new closure holds them and they were not up.
    pub started: Vec<String>,
    /// The exact Compose invocation that stopped what fell outside, so a switch is
    /// no more a matter of trust than any other action. Absent where nothing had
    /// to stop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_command: Option<Vec<String>>,
    /// Stopped, because the new closure does not hold them.
    pub stopped: Vec<String>,
}

/// What a sync asked of lemonfiber did with one curator.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "outcome")]
#[non_exhaustive]
pub enum SyncApplied {
    /// The diff was recorded in the journal and the preset written, each removal made;
    /// the sync takes the preset up when it next runs against the curator.
    #[serde(rename = "written")]
    Written,
    /// A rehearsal computed the diff and wrote nothing.
    #[serde(rename = "rehearsed")]
    Rehearsed,
    /// The curator already holds what the catalogue gives, so nothing was written.
    #[serde(rename = "unchanged")]
    Unchanged,
    /// A hand edit to the sync's configuration stands, so nothing was written over it.
    #[serde(rename = "kept")]
    Kept {
        /// The edited configuration, named as it may be shown.
        path: String,
    },
    /// Nothing was written, or not all of it.
    #[serde(rename = "refused")]
    Refused {
        /// Why, in the operator's words.
        why: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SyncApplied, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SyncApplied {
    const TAG: Option<&str> = Some("outcome");
    const KNOWN: &[&str] = &["written", "rehearsed", "unchanged", "kept", "refused"];
}

/// What reconciling one curator to the preset creates, changes and removes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SyncDiff {
    /// Each custom format to create, by name.
    pub formats_created: Vec<String>,
    /// Each custom format the preset does not name that pruning removes, by name; empty
    /// while pruning is off.
    pub formats_removed: Vec<String>,
    /// Each quality profile's minimum or cutoff score to change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_changed: Option<Vec<super::LimitChange>>,
    /// Each quality profile to create, by name.
    pub profiles_created: Vec<String>,
    /// Each score to change.
    pub scores_changed: Vec<super::ScoreChange>,
}

/// Where a quality sync stands with one curator.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SyncState {
    /// Nothing holds the curator to the preset, or it cannot be proved.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// The read-back confirmed the curator holds what the catalogue gives the preset.
    #[serde(rename = "in-sync")]
    InSync,
    /// The curator diverges from the preset, and a diff is there to apply.
    #[serde(rename = "drift")]
    Drift,
    /// A rehearsal computed a diff that has not been applied.
    #[serde(rename = "previewed")]
    Previewed,
    /// lemonfiber wrote the preset and the sync has not run against the curator since.
    #[serde(rename = "waiting")]
    Waiting,
    /// The sync ran after lemonfiber wrote, and the read-back did not confirm it.
    #[serde(rename = "failed")]
    Failed,
    /// The read-back could not read the curator: it did not answer, or refused.
    #[serde(rename = "unreached")]
    Unreached,
    /// The read-back diverged after one that confirmed it, with no write by lemonfiber
    /// between: something else writes the curator.
    #[serde(rename = "conflict")]
    Conflict,
    /// The catalogue could not be read, and the curator was left as it was.
    #[serde(rename = "source-unavailable")]
    SourceUnavailable,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
