/// One title a member's search found.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Askable {
    /// Whether its curator put it together from what the search found rather than holding
    /// it as itself, so what it is called and where it stands are only as complete as the
    /// search; left out where not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approximate: Option<bool>,
    /// Its artist or author, where it is music or books and one is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Where its cover is published, where it is music or books and has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    /// The token vouching that this member's search offered it, for their ask to hand
    /// back, where the core could sign one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    /// The id it is asked for by.
    pub id: String,
    /// Whether it is a series, a film, music or books.
    pub kind: super::TitleKind,
    /// Where it stands in the house.
    pub stands: super::Stands,
    /// What it is called.
    pub title: String,
    /// What it is within music or books, and nothing for a series or a film.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<super::TitleUnit>,
    /// The year it came out, where that is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
}

/// One kind a member may ask for now, with the units it is asked for in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AskableKind {
    /// The kind.
    pub kind: super::TitleKind,
    /// The units a title of it is asked for in, none for series and films.
    pub units: Vec<super::TitleUnit>,
}

/// Which kinds a member may ask for now.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AskableKindsReport {
    /// Each kind they may ask for now, series first.
    pub kinds: Vec<super::AskableKind>,
    /// The member asked about, by the name they are known by.
    pub member: String,
}

/// One page of what a member's search found, under their limits.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AskableReport {
    /// Whether what they ask for waits for whoever runs the house, as one sentence.
    pub approval: String,
    /// What the member may ask for: what their period allows and has left of each kind.
    pub asking: super::MemberAsking,
    /// The kinds of title the house can fetch now, which are the kinds searched.
    pub kinds: Vec<super::TitleKind>,
    /// The member the search was made for, by the name they are known by.
    pub member: String,
    /// Where the next page begins, absent on the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    /// The words searched for, trimmed.
    pub term: String,
    /// The titles on this page, in the order they were found.
    pub titles: Vec<super::Askable>,
}

/// What asking for one title came to, or would come to under a rehearsal.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct AskedReport {
    /// Whether it is a series, a film, music or books.
    pub kind: super::TitleKind,
    /// What is left of the member's allowance once it is counted.
    pub leaves: super::LeftAfter,
    /// The member it was asked for, by the name they are known by.
    pub member: String,
    /// What it came to.
    pub outcome: super::Became,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
    /// Whether the title has come out yet. One that has not is asked for, and arrives
    /// once it is out.
    pub released: bool,
    /// The reference the ask is named by on the household list, where the core keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// All of it, in one household sentence.
    pub said: String,
    /// The seasons asked for, none for a film, music or books.
    pub seasons: Vec<u32>,
    /// The id of the title asked for.
    pub title: String,
    /// What it is within music or books, and nothing for a series or a film.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<super::TitleUnit>,
}

/// Where one member stands against what a period allows them.
///
/// Four, and the one worth having is the middle: somebody told only when they have run
/// out has been told too late to do anything but wait, which is the answer this whole
/// feature exists to avoid handing anybody.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AskingStanding {
    /// Nothing is counted against them.
    #[serde(rename = "unlimited")]
    Unlimited,
    /// There is room, and comfortably.
    #[serde(rename = "within-quota")]
    WithinQuota,
    /// A fifth of the period's limit or less is left, and at least one of it.
    #[serde(rename = "near-quota")]
    NearQuota,
    /// Nothing is left, so the next thing they ask for is refused as they ask.
    #[serde(rename = "quota-exhausted")]
    QuotaExhausted,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One assertion that is not a probe, and what its recording came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Asserted {
    /// What a verdict is reported against.
    pub id: String,
    /// Which of the two it is.
    pub kind: super::Assertion,
    /// What it establishes, in one line.
    pub says: String,
    /// The service it asks.
    pub service: String,
    /// What the recording said about it.
    pub verdict: super::PluginVerdict,
}

/// Which kind of assertion a verdict is about.
///
/// A probe is reported against the capability it demonstrates and is not here. These
/// two are, because neither belongs to a capability: one gates the install of this
/// plugin and the other is a row in a register that runs every day afterwards.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Assertion {
    /// What must hold before this plugin is installed.
    #[serde(rename = "proof")]
    Proof,
    /// A check this plugin adds to the doctor's register.
    #[serde(rename = "check")]
    Check,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Whether a pass could assess drift — whether it had the record of what lemonfiber
/// last wrote to compare against.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Assessment {
    /// The expected-state record was read, or genuinely absent as on a first seed,
    /// so each connection was judged against it.
    #[serde(rename = "assessed")]
    Assessed,
    /// The expected-state record was there but could not be read — lost. Drift could
    /// not be judged this pass, and re-baselining from the current state is offered.
    #[serde(rename = "unassessable")]
    Unassessable,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One automation this stack runs.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Automation {
    /// What it does.
    pub kind: super::AutomationKind,
    /// What runs it, by the service id it runs under.
    pub name: String,
    /// Whether it works.
    pub proof: super::Proof,
}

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
