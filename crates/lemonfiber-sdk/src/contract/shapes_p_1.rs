/// What a capture came to, against the time a capture is meant to take.
///
/// Reported and never enforced. The room check already walks the trees to decide
/// whether the archive fits, so the bytes are in hand before anything is written and
/// cost nothing extra to say — and what they are measured against is the work, not a
/// clock. A wall-clock gate on a machine whose disk throughput varies by more than the
/// margin either passes for reasons unrelated to this product or fails for them, and
/// neither reading is worth having.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pace {
    /// Whether this capture is inside it.
    pub brisk: bool,
    /// The bytes a capture may move and still be expected to finish in time.
    ///
    /// Carried with the reading rather than left for a reader to look up, so a surface
    /// showing this does not need a second copy of the number to compare against.
    pub budget: u64,
    /// The bytes the captured trees came to, as the room check measured them.
    pub moved: u64,
}

/// Pairing material, and what the operator is told beside it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pairing {
    /// What is worth knowing about the address itself, where anything is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caution: Option<String>,
    /// The fingerprint in the short form a person compares with what the phone shows
    /// after typing the line in, as [`comparable`] derives it.
    pub compare: String,
    /// The material itself.
    pub material: super::PairingMaterial,
    /// What would make every paired phone refuse this machine, said now rather than
    /// discovered then. In words any surface can show: how the certificate is replaced
    /// is each surface's own to say, so this names no command.
    pub replacing: String,
    /// When it stops being good.
    pub until: super::Instant,
    /// The material as the one line a code carries and a person types.
    pub written: String,
}

/// What a phone is handed, exactly as it reads it.
///
/// Four fields and no more: a reader refuses one it does not know, which is what keeps a
/// credential from ever riding along under a name nobody thought to forbid.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PairingMaterial {
    /// Where the phone reaches the stack: an `https` address on the household network.
    pub address: String,
    /// When the material stops being good.
    pub expires: super::Instant,
    /// The certificate that address presents: SHA-256 over its DER encoding, in
    /// lower-case hex. Not the digest of its public key.
    pub fingerprint: String,
    /// The stack's own identifier: opaque, minted once from nothing and kept, and the
    /// same across every issue of the material, a change of address and a replacement of
    /// the certificate. Not the stack's name and not its version, and it carries nothing
    /// about the household or anybody in it.
    pub stack: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelArrayOfDownloader {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Vec<super::Downloader>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelArrayOfDownloaderUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelArrayOfDownloader, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelArrayOfDownloader {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelArrayOfDownloaderUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelArrayOfDownloaderUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelArrayOfQueue {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Vec<super::Queue>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelArrayOfQueueUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelArrayOfQueue, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelArrayOfQueue {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelArrayOfQueueUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelArrayOfQueueUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelArrayOfService {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Vec<super::Service>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelArrayOfServiceUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelArrayOfService, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelArrayOfService {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelArrayOfServiceUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelArrayOfServiceUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelArrayOfTransfer {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Vec<super::Transfer>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelArrayOfTransferUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelArrayOfTransfer, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelArrayOfTransfer {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelArrayOfTransferUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelArrayOfTransferUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelFrontDoorReport {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Box<super::FrontDoorReport>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelFrontDoorReportUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelFrontDoorReport, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelFrontDoorReport {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelFrontDoorReportUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelFrontDoorReportUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelHouseholdReport {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Box<super::HouseholdReport>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelHouseholdReportUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelHouseholdReport, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelHouseholdReport {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelHouseholdReportUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelHouseholdReportUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelStorage {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Box<super::Storage>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelStorageUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelStorage, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelStorage {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelStorageUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelStorageUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// A panel's content, the reason its source could not fill it, or that its source
/// is still being read.
///
/// The difference between "this panel is up to date" and "this panel's source is
/// unreachable" is the whole of degrading honestly: an unavailable panel says so,
/// in its own words, rather than showing stale data as current or blank data as
/// zero — and the panels beside it stay live. A pending panel is neither: its source
/// has not answered within the first wave of a gather, and the second fills it in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "panel")]
#[non_exhaustive]
pub enum PanelVpn {
    /// The source answered; here is the panel.
    #[serde(rename = "ready")]
    Ready {
        /// The `data` field.
        data: Box<super::Vpn>,
    },
    /// The source could not be reached, for this stated reason.
    #[serde(rename = "unavailable")]
    Unavailable {
        /// The `data` field.
        data: Box<super::PanelVpnUnavailableData>,
    },
    /// The source has not answered yet; a snapshot that follows fills the panel.
    #[serde(rename = "pending")]
    Pending,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PanelVpn, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PanelVpn {
    const TAG: Option<&str> = Some("panel");
    const KNOWN: &[&str] = &["ready", "unavailable", "pending"];
}

/// The `PanelVpnUnavailableData` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PanelVpnUnavailableData {
    /// Why the panel could not be filled, in the operator's terms.
    pub reason: String,
}

/// One part of a traced item — an episode of a series. A film has no parts: the item is
/// the whole, and a trace of it says all there is to say. A series does not, which is the
/// gap this closes: "the show is imported" is true the moment one episode lands, and reads
/// as done while nine are still missing.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Part {
    /// Its number within that season.
    pub number: u32,
    /// Which season it belongs to.
    pub season: u32,
    /// How far this one part got, on the same scale as the item as a whole.
    pub stage: super::Stage,
    /// Its title, as a person would name it.
    pub title: String,
}

/// Something a member was part-way through, and how far.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartWay {
    /// Where its backdrop is served, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backdrop: Option<String>,
    /// The certificate the door presents, which a client pins, beside any location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door: Option<super::Pinned>,
    /// The identifier the server tells it apart by, which is what asking to play one
    /// of them names.
    pub id: String,
    /// How long it runs, in whole seconds, where the server knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u64>,
    /// Which of the kinds this product deals in it is.
    pub medium: super::Medium,
    /// How far in they got, in whole seconds.
    pub position: u64,
    /// Where its poster is served, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poster: Option<String>,
    /// Where it streams from, where it plays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_from: Option<String>,
    /// What it is called, in the words the server holds it under.
    pub title: String,
    /// Why no location is stated, where none is, by the code that names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocated: Option<super::Obstacle>,
    /// The year it came out, where the server knows one. Absent rather than guessed:
    /// two films share a title far more often than they share a title and a year.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
}

/// What one member was part-way through, most recent first.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PartWayReport {
    /// Whether it could be read at all. An empty list and an unread one are different
    /// answers, and what could not be read is said in `findings`.
    pub available: bool,
    /// What stood in the way of this read, each by the code that names it.
    pub findings: Vec<super::Obstacle>,
    /// The identifier the media server files them under.
    pub id: String,
    /// The member this was asked for, by the name they are known by.
    pub member: String,
    /// Each title or episode, how far in, and where it is served.
    pub part_way: Vec<super::PartWay>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
}

/// Where a refusal's words were carried, and when.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Passed {
    /// When the attempt was made, absent on a record kept without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<super::Instant>,
    /// The services they reached, by the names the member knows them by. Empty where
    /// there was nowhere this could send.
    pub to: Vec<String>,
}

/// What setting the password came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PasswordReport {
    /// Whether every device key registered under the password before was revoked.
    pub device_keys_revoked: bool,
}

/// What one download client said about being paused or resumed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PausedClient {
    /// The client, by the name the stack knows it under.
    pub client: String,
    /// What it read back after it was asked. Absent on a rehearsal, which asks nothing,
    /// and where the client could not be reached.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<super::Pulling>,
    /// Why it could not be reached, in its own words where it gave any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreached: Option<String>,
    /// Whether it was fetching before it was asked, where it said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<super::Pulling>,
}

/// Which of the two was asked for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Pausing {
    /// Stop every download client fetching.
    #[serde(rename = "pause")]
    Pause,
    /// Let every download client fetch again.
    #[serde(rename = "resume")]
    Resume,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What pausing or resuming every download client came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PausingReport {
    /// Which of the two was asked for.
    pub asked: super::Pausing,
    /// What a resume runs into where a spent cap had stopped the clients: they are let
    /// go as asked, and the cap stops them again the next time the line is checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caution: Option<String>,
    /// Every download client the stack runs, in the order the stack declares them.
    pub clients: Vec<super::PausedClient>,
    /// The offer this answers: every client and what it said it was doing before it was
    /// asked anything, named so that a request carrying it back acts on those clients
    /// in those states or is refused.
    pub offer: String,
    /// Whether this was a rehearsal: what each client is doing now, with nothing asked
    /// of any of them.
    pub rehearsed: bool,
}

/// Which side of the household's day a moment falls on.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Period {
    /// People are up and using the line, so the stack is held back.
    #[serde(rename = "active")]
    Active,
    /// The house is asleep and the line is the stack's.
    #[serde(rename = "quiet")]
    Quiet,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where an in-flight or finished setup stands in its lifecycle.
///
/// The persisted marker a later run reads to tell answers still being gathered
/// from a half-written apply. Only these four are ever written: the two states a
/// run infers instead of storing — no setup at all, and an apply that stopped
/// mid-write — are read off the world rather than trusted from a file (see
/// [`Status`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Phase {
    /// Still gathering answers. Resumable, and nothing has touched disk.
    #[serde(rename = "in-progress")]
    InProgress,
    /// Every applicable question answered, awaiting the operator's confirmation.
    #[serde(rename = "reviewing")]
    Reviewing,
    /// Writing configuration and starting services — the one non-atomic phase,
    /// and so the only marker whose persistence signals an interrupted run.
    #[serde(rename = "applying")]
    Applying,
    /// Configuration written and valid.
    #[serde(rename = "applied")]
    Applied,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One file inside a bundle: the name it will carry, and what it holds.
///
/// Held in memory rather than written as it is gathered, because everything is read back
/// before anything is written. A bundle that had already put one file on disk when it
/// found a credential in the next would have to be unwritten, and unwriting is the kind of
/// thing that half-works.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Piece {
    /// What it holds, already redacted.
    pub body: String,
    /// What it is called inside the bundle.
    pub name: String,
}

/// The certificate a guarded door presents, as a client pins it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Pinned {
    /// SHA-256 over the certificate's DER encoding, lower-case hex.
    pub fingerprint: String,
}

/// What will be run, and what was left out.
///
/// Serialisable because it is an answer in its own right: asking what a form
/// would do is a question a script asks as readily as a person, and the plan a
/// lifecycle report carries is this same value rather than a retelling of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    /// Profiles the closure asked for that the configuration does not support.
    pub dropped: Vec<super::Dropped>,
    /// The services those profiles hold, each with what it needed and who asked.
    ///
    /// The same answer as [`Self::dropped`], a service at a time. A surface showing what
    /// did not start shows services, and one holding its own copy of which service sits
    /// in which profile would be a second copy of the stack's vocabulary.
    pub filtered: Vec<super::Filtered>,
    /// What the stack estimates the services that would start need.
    pub footprint: super::Footprint,
    /// The forms the operator named, in the order they named them.
    pub forms: Vec<String>,
    /// Each part this build carries that the forms hold and this machine has never run,
    /// offered as an install from the build before a start writes anything; answered by
    /// [`Self::offer`]. Empty on every plan but a preview's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installing: Option<Vec<super::UpInstallOffered>>,
    /// The offer a start answers to take every install in [`Self::installing`], where it
    /// could be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The profiles to activate, sorted so the command is reproducible.
    pub profiles: Vec<String>,
    /// Which of [`Self::services`] are already running, where a form's introspection
    /// asked the engine.
    ///
    /// Starting a form leaves what is already running as it is, so a running service
    /// is not one the start would bring up. Absent where nothing asked, which is every
    /// plan but a preview's; `null` where the engine would not say, which is never said
    /// as nothing running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<Vec<String>>,
    /// The services those profiles start, in the order the stack declares them.
    ///
    /// A service belongs to exactly one profile, so a service two named forms
    /// both reach is here once. That is a property of the manifest rather than
    /// of a pass over this list: the union is over profiles, and a service
    /// appearing twice is not a state this can hold.
    pub services: Vec<String>,
    /// Each installed plugin naming a form this stack no longer declares, with those
    /// forms: a plugin that joins none of the rest does not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vanished: Option<Vec<super::Vanished>>,
}

/// The origin a browser plays a title from, as a content security policy names it:
/// its scheme, host and port alone.
pub type PlayOrigin = String;

/// Where one title plays from in a member's browser, at the stack's front door, on a
/// pass sealing a session on their own account.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlayReport {
    /// The title or episode, by the identifier the shelf lists it under.
    pub id: String,
    /// When the pass lapses, in whole seconds since the Unix epoch. A browser hands it
    /// back for a new one before then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lapses: Option<u64>,
    /// The member it plays as, by the name they are known by.
    pub member: String,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
    /// The playlist it plays from at the front door, carrying its pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_from: Option<String>,
    /// Why nothing is located, where nothing is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unlocated: Option<super::Obstacle>,
}

/// Somebody watching something now, as the media server lists the session.
///
/// Who and what, and where: what a household recognises about somebody watching. No
/// stream, no bitrate and no transcode reason, because a member is not choosing one and
/// a surface handed those would have to decide not to draw them.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Playback {
    /// What the device it plays on calls itself.
    pub device: String,
    /// The episode's number within its season, where the server numbers one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<u32>,
    /// Which of the kinds this product deals in it is. An episode is of a series.
    pub medium: super::Medium,
    /// The name the account is known by.
    pub member: String,
    /// The identifier the server files the account under.
    pub member_id: String,
    /// Whether it is paused rather than playing.
    pub paused: bool,
    /// The season an episode is in, where the server numbers one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
    /// The series an episode belongs to, where it is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    /// What is playing, in the words the server holds it under: an episode's own name
    /// where it is an episode.
    pub title: String,
}

/// How far the backfill has come.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaybackBackfill {
    /// Whether the recorder is asked to look again at its next wake.
    pub asked: bool,
    /// Whether it has reached the newest play the server reports.
    pub done: bool,
    /// Where the history kept begins: the oldest play held, or the instant the recorder
    /// began listening where nothing older was backfilled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon: Option<super::Instant>,
    /// The start of the newest play the backfill has taken; absent before its first page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reached: Option<super::Instant>,
    /// Whether the server keeps playback reporting to backfill from.
    pub reporting: super::PlaybackReporting,
}

/// One day's totals, naming no member and no title.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaybackDay {
    /// The day, in UTC, as `YYYY-MM-DD`.
    pub day: String,
    /// How many plays started on it.
    pub plays: u64,
    /// How many seconds were watched on it.
    pub seconds: u64,
}

/// Whether the media server keeps playback reporting.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PlaybackReporting {
    /// It does.
    #[serde(rename = "kept")]
    Kept,
    /// It does not, so nothing older than the recorder's first wake is held.
    #[serde(rename = "not-kept")]
    NotKept,
    /// It has not been asked yet.
    #[serde(rename = "unasked")]
    Unasked,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where playback statistics stand.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PlaybackState {
    /// No media server answers what is played on it.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// The proof has not held.
    #[serde(rename = "verifying")]
    Verifying,
    /// Sessions are recorded and read back.
    #[serde(rename = "ingesting")]
    Ingesting,
    /// The backfill has reached the newest play the server reports.
    #[serde(rename = "backfilled")]
    Backfilled,
    /// The server keeps no playback reporting, so only what was heard is held.
    #[serde(rename = "forward-only")]
    ForwardOnly,
    /// The media server does not answer; the figures are the last known.
    #[serde(rename = "degraded")]
    Degraded,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Whether the record of viewing works, and what a playback-stats command did with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlaybackStatsReport {
    /// How far the backfill from the server's playback reporting has come.
    pub backfill: super::PlaybackBackfill,
    /// Each day kept, oldest first, with its totals, naming no member and no title.
    pub days: Vec<super::PlaybackDay>,
    /// Whether this machine runs the recorder.
    pub hosted: bool,
    /// How many days are kept.
    pub keep_days: u32,
    /// When a session was last heard; absent where none has been.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_heard: Option<super::Instant>,
    /// Whether the record is proved against the media server.
    pub proof: super::Proof,
    /// Whether this was a rehearsal: a backfill asked for asks nothing.
    pub rehearsed: bool,
    /// Whether the figures are the last known while the media server does not answer.
    pub stale: bool,
    /// Where it stands.
    pub state: super::PlaybackState,
}

/// What is playing now, and whose sessions were asked about.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlayingReport {
    /// Whether the media server could be asked at all.
    ///
    /// Nobody watching and a server that would not say are different answers, and
    /// collapsing them would report a quiet house on the day the media server was down.
    /// Anything that could not be read is said in `findings` and this goes false.
    pub available: bool,
    /// What stood in the way of this reading, each by the code that names it.
    ///
    /// Always written, empty or not, so a reader never has to guess what an absent
    /// field means.
    pub findings: Vec<super::Obstacle>,
    /// The member this was narrowed to, by the name they are known by, or empty where
    /// it is every session in the house.
    pub member: String,
    /// Every session playing something, in the order the media server lists them. How
    /// many are playing is how many these are, rather than a count kept beside them.
    pub sessions: Vec<super::Playback>,
}

/// One capability a placed service asks for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginAsking {
    /// The core capability asked for.
    pub capability: String,
    /// Whether every service that fills it is reached rather than one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each: Option<bool>,
    /// The medium the filler it reaches files, where it narrows the ask to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<String>,
    /// The media it asks a filler of, where it narrows the ask to the fillers of those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_types: Option<Vec<String>>,
    /// The upstream's own API it talks in, or every API it talks in any of, which it
    /// reaches in place of the adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<super::Apis>,
}
