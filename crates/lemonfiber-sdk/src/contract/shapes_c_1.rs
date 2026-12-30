/// Who is calling.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "as")]
#[non_exhaustive]
pub enum Caller {
    /// The operator, on a session opened with the machine's password.
    #[serde(rename = "operator")]
    Operator,
    /// A household member, on a session of their own.
    #[serde(rename = "member")]
    Member {
        /// The id the media server files them under.
        id: String,
    },
    /// A program, on a key the operator or a member minted for it.
    #[serde(rename = "key")]
    Key {
        /// The key's name.
        name: String,
        /// What it admits: `read`, `act` or `member:<name>`.
        scope: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Caller, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Caller {
    const TAG: Option<&str> = Some("as");
    const KNOWN: &[&str] = &["operator", "member", "key"];
}

/// What the session or key a request carried came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "standing")]
#[non_exhaustive]
pub enum Calling {
    /// Somebody this run admits.
    #[serde(rename = "known")]
    Known {
        /// Who they are.
        caller: Box<super::Caller>,
    },
    /// Nobody this run admits.
    #[serde(rename = "nobody")]
    Nobody,
    /// A member the media server could not be asked about.
    #[serde(rename = "unconfirmed")]
    Unconfirmed,
    /// A key held back by too many wrong answers.
    #[serde(rename = "held")]
    Held {
        /// How many whole seconds are left to wait.
        retry_after: u64,
    },
    /// A key that crossed a network in the clear.
    #[serde(rename = "exposed")]
    Exposed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Calling, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Calling {
    const TAG: Option<&str> = Some("standing");
    const KNOWN: &[&str] = &["known", "nobody", "unconfirmed", "held", "exposed"];
}

/// One completed download, and what reclaiming it would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Candidate {
    /// What it occupies.
    pub bytes: u64,
    /// What removing it costs, where it costs anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// What both sides call it.
    pub name: String,
    /// Where it stands.
    pub standing: super::SeedingStanding,
}

/// A monthly allowance, and what to do at the end of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cap {
    /// What happens when it is reached, chosen when the cap was declared.
    pub exceeded: super::WhenExceeded,
    /// The allowance, in bytes.
    pub monthly: u64,
}

/// Every capability this stack has, by the path its request is served at.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Capabilities {
    /// What each comes to for the credential that asked. A request this stack does
    /// not have is absent rather than listed as anything.
    pub capabilities: std::collections::BTreeMap<String, super::CapabilityState>,
    /// Whose credential asked.
    pub scope: super::CredentialScope,
    /// The stack's own identifier, the one pairing material carries, to every credential
    /// alike: what tells two credentials apart from two stacks. Never the address or the
    /// certificate, which re-pairing exists to change. Absent only where this machine
    /// has nowhere to keep one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    /// Each of a household member's own acts not working right now because a service it
    /// needs carries a mark, told in the household's words; absent to every other
    /// credential, and while no mark stalls an act this member may do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stalled: Option<Vec<super::StalledAct>>,
}

/// What one capability comes to for the credential that asked.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CapabilityState {
    /// This stack can do it, and this credential may.
    #[serde(rename = "available")]
    Available,
    /// The stack has it, and this machine is not set up for it: a setting is switched off,
    /// or something it needs is missing.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// The stack has it, and this credential may not ask for it.
    #[serde(rename = "unpermitted")]
    Unpermitted,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What the line was measured to carry.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Capacity {
    /// Bytes a second down.
    pub down: u64,
    /// Where the figure came from.
    pub source: super::Source,
    /// When it was taken, in seconds since the epoch.
    pub taken: u64,
    /// Whether the path it was measured over goes through the VPN tunnel.
    pub through_tunnel: bool,
    /// Bytes a second up.
    ///
    /// Measured apart from the download, because a home connection is asymmetric
    /// and a single figure for both would make every upload share far larger than
    /// the operator meant.
    pub up: u64,
}

/// What adopting one existing service would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CarryingReport {
    /// Whether its database must be backed up before lemonfiber opens it.
    pub backup_first: bool,
    /// What that means for this service's data, in the operator's terms.
    pub because: String,
    /// The version standing here now.
    pub existing: String,
    /// The version lemonfiber pins.
    pub ours: String,
    /// Whether lemonfiber will not do this at all.
    pub refused: bool,
    /// The service, by the name lemonfiber runs it under.
    pub service: String,
    /// Which of the two is the later, in one word.
    pub verdict: String,
}

/// Why the catalogue's index was not read.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CatalogueFailure {
    /// The problem code an install by name would be refused with.
    pub code: String,
    /// What went wrong, in one line.
    pub summary: String,
}

/// What this stack holds, and what it used to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CatalogueReport {
    /// The services this stack has dropped, in the order it records them.
    ///
    /// Empty for a stack that has never dropped anything, which is a different thing
    /// from a stack that keeps no record — and told apart by the fact that a stack
    /// keeping no record cannot be read as having dropped something it did.
    pub removed: Vec<super::RemovedService>,
    /// The services, in the order the stack declares them.
    ///
    /// Every service the manifest holds rather than the ones some form would start:
    /// what a service is *for* is the question being asked, and an answer narrowed to
    /// what is running would leave the operator unable to ask about the one they are
    /// deciding whether to run.
    pub services: Vec<super::CataloguedService>,
}

/// One plugin the catalogue offers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CataloguedPlugin {
    /// What it does, in its author's words.
    pub description: String,
    /// The plugin's id, which is the name it is installed by.
    pub id: String,
    /// The version installed on this machine. Absent where it is not installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed: Option<super::InstalledVersion>,
    /// What it calls itself.
    pub name: String,
    /// The version the catalogue reviewed.
    pub version: String,
    /// What the household is without it.
    pub without_it: String,
}

/// What one service is for, as the stack declares it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CataloguedService {
    /// How much its absence matters.
    pub criticality: super::Criticality,
    /// What it does for the operator, in plain language.
    pub describes: String,
    /// The service's id, which is also its Compose service name.
    pub id: String,
    /// What it is called in front of an operator.
    pub name: String,
    /// What going without it costs.
    ///
    /// Carried beside the description rather than left to a separate question,
    /// because the pair is what turns an inventory into a judgement: knowing that
    /// Bazarr finds subtitles says nothing about whether its being down matters.
    pub without_it: String,
}

/// One thing that could be behind a symptom, and how to tell it from the others.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Cause {
    /// What is wrong.
    pub because: String,
    /// What to do about it.
    pub fix: String,
    /// How to tell this cause from the others under the same symptom.
    pub tell: String,
}

/// What reading or answering a replacement of the certificate came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CertificateReport {
    /// What replacing it means for a browser reaching a surface over it.
    pub browsers: String,
    /// That fingerprint in the short form a person compares with what a phone shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare: Option<String>,
    /// What replacing it means for every phone already paired.
    pub consequence: String,
    /// The device keys standing, by name: phones that prove the operator, each of which
    /// is paired again. Nothing where they could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_keys: Option<Vec<String>>,
    /// The certificate a phone pins: the new one where it was replaced, the one presented
    /// now where it was not, and nothing where none is kept or what is kept cannot be
    /// read. SHA-256 over its DER encoding, in lower-case hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// What answering this reading carries, with the operator password, to replace it.
    /// Nothing once it was replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The pairing material for the new certificate, which a phone is paired again
    /// with. Nothing until it was replaced, or where none can be made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pairing: Option<super::Pairing>,
    /// The push endpoints registered, by name, each on a phone that is paired again.
    /// Nothing where they could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_endpoints: Option<Vec<String>>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Whether it was replaced. Read without an offer, it is not, and what replacing it
    /// costs is what is said.
    pub replaced: bool,
    /// Why no pairing material could be made for the new certificate, where none could.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpaired: Option<String>,
}

/// One change lemonfiber made, and whether it could be put back.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChangeReport {
    /// How many changes that one operation made, this one among them.
    ///
    /// An operation is the unit an operator agreed to, and undoing half of one leaves a
    /// machine in a state nobody chose — so what a single line would take with it is on
    /// the line rather than left to be counted off the list.
    pub alongside: u64,
    /// When it was made, in whole seconds since the Unix epoch.
    ///
    /// **`0` means the clock was unreadable when the change was written**, not that it
    /// was made at the epoch: it is how a machine whose clock would not answer stamps a
    /// change. Two changes both stamped `0` were not made at the same moment, and a
    /// reader showing it as a date in 1970 would be inventing one.
    pub at: super::Instant,
    /// Why it could not go further, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub because: Option<String>,
    /// What it did, in the operator's terms.
    pub did: String,
    /// What to do instead, where there is something.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    /// The operation that made it — a seed, a reconfigure, an applied fix — so a
    /// history reads as what happened rather than as bare diffs.
    pub operation: String,
    /// How far it could be put back.
    pub reversal: super::ChangeReversal,
    /// What it was made to.
    pub target: String,
}

/// How far a change can be put back.
///
/// Published as the closed set it is, rather than as a word a reader has to trust will
/// be one of three: a surface that lays out a history branches on it, and a set the
/// contract names is one a generated reader can match exhaustively.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ChangeReversal {
    /// It can be put back exactly.
    #[serde(rename = "whole")]
    Whole,
    /// Some of it can, and the rest is stated rather than attempted.
    #[serde(rename = "partial")]
    Partial,
    /// None of it can.
    #[serde(rename = "none")]
    None,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What one run of this command did to the machine.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Changed {
    /// The forms the guard on the data location guards from now on; none for every other
    /// command, and where it was taken back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// The forms it guarded before, where it was installed already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms_before: Option<Vec<String>>,
    /// Whether it installed it, rather than took it back.
    pub installed: bool,
    /// The command it acted on.
    pub name: String,
    /// Whether this was a rehearsal, in which case nothing above happened.
    pub rehearsed: bool,
    /// Whether it started the command, which only installing does.
    pub started: bool,
    /// Everything it wrote or removed, so nothing goes unnamed in either direction.
    pub touched: Vec<String>,
}

/// Whether the record describes what this build could have shipped.
///
/// The three the specification names, and the distinction between the last two is
/// the one worth keeping: being behind the tags is a lag, and contradicting them is
/// a fault.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ChangelogState {
    /// The record holds this build's release, and claims nothing later.
    #[serde(rename = "current")]
    Current,
    /// This build's release has no notes yet, which is where a tag leaves things.
    #[serde(rename = "pending")]
    Pending,
    /// The record and what this build could have shipped disagree.
    #[serde(rename = "stale")]
    Stale,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One live TV channel, as one member's account may watch it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Channel {
    /// The identifier the server tells it apart by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The programme on it now, where the server knows one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<super::Programme>,
    /// Its number, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

/// The live TV channels one member may watch, each with the programme on it now.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ChannelsReport {
    /// Each channel their own account may watch whose programme now is within their
    /// limits. Empty where their account may not watch live TV.
    pub channels: Vec<super::Channel>,
    /// The identifier the media server files them under.
    pub id: String,
    /// The member this was asked for, by the name they are known by.
    pub member: String,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
}

/// What to do about an interrupted apply, once one is found.
///
/// The three exits the setup wizard promises for its one dangerous state: keep
/// going, walk it back, or drop it entirely. A surface offers these; [`Recovery`]
/// turns the chosen one into the work it means.
///
/// Read back as well as built, because the surface offering them may not be in this
/// process: a browser sends the one the operator picked by the name it is written
/// under here.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Choice {
    /// Carry on from where apply stopped, keeping what was already written.
    #[serde(rename = "resume")]
    Resume,
    /// Undo what was written and return to the reviewed answers, ready to apply
    /// again.
    #[serde(rename = "roll-back")]
    RollBack,
    /// Undo what was written and discard the answers too, back to a clean slate.
    #[serde(rename = "start-over")]
    StartOver,
}

/// One value a setting accepts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Choosable {
    /// What choosing it means, where its manifest, or the core for one of its own, says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The values of other settings under which it is a choice: each setting with the
    /// values it has to hold one of, and none where it always is.
    pub needs: std::collections::BTreeMap<String, Vec<String>>,
    /// Whether it is a choice now.
    pub open: bool,
    /// The value.
    pub value: String,
}

/// How the front door came to be the one it is.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "chosen")]
#[non_exhaustive]
pub enum Chosen {
    /// Worked out from what the stack declares, which is what a stack whose
    /// operator has named nothing answers.
    #[serde(rename = "derived")]
    Derived,
    /// Named by the operator, by the id the stack declares it under, and it is the
    /// door.
    #[serde(rename = "named")]
    Named {
        /// The `door` field.
        door: String,
    },
    /// Named by the operator and refused. The worked-out door stands, and this
    /// carries what was named and why it is not it.
    #[serde(rename = "refused")]
    Refused {
        /// The `door` field.
        door: Box<super::Refusal>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Chosen, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Chosen {
    const TAG: Option<&str> = Some("chosen");
    const KNOWN: &[&str] = &["derived", "named", "refused"];
}

/// Where somebody chose their password.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ChosenAt {
    /// On the page their personal link opened.
    #[serde(rename = "page")]
    Page,
    /// In the app.
    #[serde(rename = "app")]
    App,
    /// At the media server.
    #[serde(rename = "media-server")]
    MediaServer,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Everything a plugin's source says, and what this build makes of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Claimed {
    /// What every verdict in this report was reached against.
    pub against: super::PluginEvidence,
    /// What its services declare they can do.
    pub capabilities: Vec<super::Claiming>,
    /// The checks it contributes, against the recordings they name.
    ///
    /// Reported and never counted against the install. A contributed check reports on a
    /// running stack rather than gating one, so a check that its own recording refuses
    /// is a check doing its job on a machine in the state it was recorded in — which is
    /// a different fact from a claim its recordings refute.
    pub checks: Vec<super::Asserted>,
    /// What it adds to lemonfiber's own registers.
    pub contributions: Vec<super::Contributed>,
    /// The extension points generation it was held to.
    pub extension_points_version: u32,
    /// The plugin's id.
    pub id: String,
    /// Whether this plugin would be installed as it stands.
    ///
    /// Carried rather than left for a reader to work out. It is one rule over two of
    /// the fields above, and a consumer deciding it for itself would be a second copy
    /// of that rule — free to disagree with the exit status this same answer produces.
    pub installable: bool,
    /// Its human-facing name.
    pub name: String,
    /// What must hold before it is installed, against the recordings it ships.
    pub proofs: Vec<super::Asserted>,
    /// Everything the two published vocabularies refuse, in one pass.
    pub refusals: Vec<super::Violation>,
    /// The author's own version of it.
    pub version: String,
    /// The capability vocabulary generation it was held to.
    ///
    /// Carried for the reason every other read under this word carries one: an author
    /// comparing what they were refused for with what they read needs to know whether
    /// the difference is their manifest or this build.
    pub vocabulary_version: u32,
}

/// One capability a plugin's service declares, and what this build makes of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Claiming {
    /// What asking for it would come to, or nothing where nothing can ask.
    ///
    /// A namespaced capability has no answer here rather than an empty one: nothing
    /// consumes it, which is what *inert* means, and reporting it as unfilled would be
    /// describing a gap where there is a design.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filling: Option<super::Filling>,
    /// The capability's name.
    pub name: String,
    /// Whether it is this plugin's own rather than one from the core vocabulary.
    pub own: bool,
    /// Every probe the claim binds, in the order the vocabulary declares them.
    pub probes: Vec<super::ProbeRan>,
    /// The service declaring it.
    pub service: String,
    /// How far the claim has been shown.
    pub shown: super::Shown,
}

/// What asking a curator to remove one file came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Cleaned {
    /// It was removed.
    #[serde(rename = "removed")]
    Removed,
    /// It was kept: the curator could not be asked, or refused.
    #[serde(rename = "kept")]
    Kept,
    /// It was gone already, by other means.
    #[serde(rename = "already-gone")]
    AlreadyGone,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One file an apply asked a curator to remove.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanedFile {
    /// What asking came to.
    pub came_to: super::Cleaned,
    /// The curator filing it, by its service id.
    pub curator: String,
    /// Where it was, as the curator held it.
    pub path: String,
    /// The title it is of, as the curator holds it.
    pub title: String,
    /// Why it was kept; absent where it was not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What the last apply came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupApplied {
    /// When it was applied.
    pub at: super::Instant,
    /// Each file it asked a curator to remove, and what that came to.
    pub files: Vec<super::CleanedFile>,
    /// The plan applied, by its id.
    pub plan: String,
}

/// One file a rule chose, with what it holds.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupCandidate {
    /// The episodes it holds by their season and number; none for a film.
    pub episodes: Vec<super::EpisodeNumbers>,
    /// What the household's playback says of it, naming nobody.
    pub evidence: super::CleanupEvidence,
    /// The file.
    pub file: super::CleanupFile,
    /// The rule that chose it.
    pub rule: super::CleanupRule,
}

/// What the household's playback says of a candidate, naming nobody.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupEvidence {
    /// How many plays of it were finished.
    pub finished: u64,
    /// When anybody last played it.
    pub last_played: super::Instant,
}

/// One file a candidate removes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupFile {
    /// The curator's id for it.
    pub id: super::CuratorId,
    /// Where it is, as the curator holds it.
    pub path: String,
    /// How large it is, in bytes.
    pub size: u64,
}

/// A cleanup plan: every candidate, by the title it is of, with the space each reclaims,
/// the rule that chose it and its evidence.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupPlan {
    /// When it was drawn.
    pub drawn: super::Instant,
    /// The SHA-256 of its candidates with each one's files, sizes and evidence, in
    /// lower-case hexadecimal: what `cleanup-apply` takes.
    pub id: String,
    /// How many bytes applying it reclaims.
    pub reclaims: u64,
    /// Each title a candidate is of, whole.
    pub titles: Vec<super::CleanupTitle>,
}

/// Where library cleanup stands, and what a cleanup command did.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupReport {
    /// What the last apply came to; absent where nothing was applied yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub applied: Option<super::CleanupApplied>,
    /// How many days without a play keep an item from being a candidate.
    pub idle_days: u32,
    /// Whether the plan drawn last matched nothing, so there is nothing to confirm.
    pub nothing_matches: bool,
    /// The plan last drawn and not yet applied; absent where none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<super::CleanupPlan>,
    /// Whether it is proved against the record of playback, the request service and the
    /// curators.
    pub proof: super::Proof,
    /// Why the last plan asked for was refused, where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// Whether this was a rehearsal: a plan drawn is not kept and an apply removes nothing.
    pub rehearsed: bool,
    /// Where it stands.
    pub state: super::CleanupState,
}

/// The rule that chose a candidate.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CleanupRule {
    /// Played at least once, nobody has played it within the idle days, no request for it
    /// is open and nobody who asked for it has left it unfinished within them.
    #[serde(rename = "played-and-idle")]
    PlayedAndIdle,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where library cleanup stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CleanupState {
    /// No media server in this stack reports what is played, or no curator files video,
    /// so cleanup does not run.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// No plan is waiting to be confirmed.
    #[serde(rename = "idle")]
    Idle,
    /// A plan answered by a rehearsal, nothing removed.
    #[serde(rename = "dry-run")]
    DryRun,
    /// A plan is drawn and waits for the operator to confirm it.
    #[serde(rename = "awaiting-confirmation")]
    AwaitingConfirmation,
    /// A confirmed plan is being applied.
    #[serde(rename = "cleaning")]
    Cleaning,
    /// The record of playback, the request service or a curator could not be read, so no
    /// candidate is chosen.
    #[serde(rename = "degraded")]
    Degraded,
    /// The operator holds cleanup: plans are drawn, none applied.
    #[serde(rename = "held")]
    Held,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One title the plan holds candidates of, each answered on its own.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CleanupTitle {
    /// Each candidate of it, one file each.
    pub candidates: Vec<super::CleanupCandidate>,
    /// The curator filing it, by its service id.
    pub curator: String,
    /// The curator's id for it.
    pub id: super::CuratorId,
    /// The kind of media it is.
    pub kind: super::MediaKind,
    /// What it is called, as the curator holds it.
    pub title: String,
}

/// Whether the torrent client takes the cross-seed tool's credential.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum ClientStanding {
    /// It does.
    #[serde(rename = "accepted")]
    Accepted,
    /// It does not, and nothing is added until it does.
    #[serde(rename = "halted")]
    Halted {
        /// Why, in the tool's words.
        why: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<ClientStanding, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for ClientStanding {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["accepted", "halted"];
}

/// A stable identifier for a kind of problem.
///
/// Stability is the whole point: an operator who searches for a code should find
/// the same answer a year later. Every code is declared in the error crate's `codes`
/// module, and a code is never recycled.
pub type Code = String;

/// One download still coming down when the removal was asked for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Coming {
    /// What it is, as the client names it.
    pub name: String,
    /// How far along, from zero to a hundred.
    pub progress: u8,
}

/// How far through a play got.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum Completion {
    /// Watched to the end, or near enough.
    #[serde(rename = "finished")]
    Finished,
    /// Part of the way.
    #[serde(rename = "partly")]
    Partly {
        /// How far, in whole percent.
        percent: u8,
    },
    /// The device reported no position, so how far is not known.
    #[serde(rename = "unknown")]
    Unknown,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<Completion, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Completion {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["finished", "partly", "unknown"];
}

/// What a whole set of services amounts to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Condition {
    /// Nothing is running.
    #[serde(rename = "inactive")]
    Inactive,
    /// Running, with at least one service in a state that wants attention.
    #[serde(rename = "degraded")]
    Degraded,
    /// Some services are up and others are not.
    #[serde(rename = "partial")]
    Partial,
    /// Everything expected is up and answering.
    #[serde(rename = "active")]
    Active,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The difference between the configuration in force and the one proposed.
///
/// One setting, because one call changes one setting. What makes it a diff rather than
/// a value is `from`: an operator deciding whether to go ahead is deciding between two
/// things, and a report that showed only the new one would be asking them to remember
/// the old one correctly.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigChange {
    /// Whether applying it is cheap or consequential.
    pub cost: super::Cost,
    /// What it holds now, withheld where it is a credential, and absent where the
    /// setting holds nothing yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The setting the change names.
    pub key: String,
    /// What it would hold, withheld the same way.
    pub to: String,
}

/// The answer to a configuration command.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConfigReport {
    /// Whether this command changed, or would change, a setting.
    pub changed: bool,
    /// What this change costs, where making it decides something with a
    /// consequence — moving the library, turning port forwarding off, or naming a
    /// front door. Stated for a change that is only staged as well as one that
    /// landed, since the moment before it happens is the moment it is worth reading.
    /// Absent for a read, and for a change to a setting nobody catalogued a cost for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// Every consumer of the credential a landed change replaced, and how far the change
    /// reached it. Empty where the change replaced no credential that is handed on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consumers: Option<Vec<super::Propagation>>,
    /// Every answer setup writes, in the catalogue's order, whether or not anything holds
    /// it. Never a value: a value is read where it is held, withheld there as it is.
    pub decisions: Vec<super::DecisionReport>,
    /// Whether this was a rehearsal, so a change that `changed` reports was one
    /// that *would* be made rather than one that was.
    pub rehearsed: bool,
    /// The difference between the configuration in force and the one proposed, and
    /// where that proposal stands: applied, staged for a confirmation, turned away,
    /// or nothing to do. Absent for a read, which proposes nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<super::Review>,
    /// The settings asked about — one for a lookup, all of them for a listing.
    pub settings: Vec<super::SettingReport>,
    /// Each area the operator declared unmanaged, in the order written, with what it
    /// covers now. Empty where nothing is declared. An area and a reason are the
    /// operator's own text, to be shown as plain text.
    pub unmanaged: Vec<super::UnmanagedReport>,
    /// How many declared areas `unmanaged` leaves out for being too many.
    pub unmanaged_more: u64,
}
