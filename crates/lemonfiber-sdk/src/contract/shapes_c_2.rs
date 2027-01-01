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

/// A port lemonfiber wants for a service that something else already answers on.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ConflictReport {
    /// The project already holding it.
    pub held_by: String,
    /// The host port both want.
    pub port: u16,
    /// The lemonfiber service that would publish it.
    pub wanted_by: String,
}

/// What a plugin's recordings say about the contracts its adapters speak.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Conformed {
    /// Every case of every contract an adapter speaks, as its recording answered it.
    pub cases: Vec<super::Judged>,
    /// Whether nothing is refused and every case passed.
    pub conforms: bool,
    /// The plugin's id.
    pub id: String,
    /// Everything the manifest is refused for, which no recording can make up for.
    pub refusals: Vec<super::Violation>,
}

/// One line of the accounting.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Consumption {
    /// What it is about.
    pub category: super::SpaceCategory,
    /// What getting it back would cost.
    pub reclaim: super::Reclaim,
    /// What it occupies, counted both ways.
    pub tally: super::Tally,
}

/// Everything gathered for a bundle, and everything that could not be.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contents {
    /// What could not be collected, named.
    ///
    /// Named rather than passed over: a bundle from a machine whose diagnostics will not
    /// run is exactly the bundle worth having, and a gap nobody mentions reads as an
    /// absence of trouble rather than as an absence of information.
    pub missing: Vec<String>,
    /// The files, in the order a reader would want them.
    pub pieces: Vec<super::Piece>,
    /// Where and when it came from.
    pub taken: super::Taken,
    /// How it was made, and what its operator chose.
    pub terms: super::Terms,
}

/// One row a plugin adds to a register lemonfiber already runs.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contributed {
    /// The point it is made at.
    pub at: String,
    /// The check a remedy is for, where this is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#for: Option<String>,
    /// The identity it holds, namespaced with the plugin's id.
    pub id: String,
    /// What it says, in one line.
    pub says: String,
}

/// A row in a register lemonfiber already runs.
///
/// The fields beyond `at` and `id` are the row its point declares, and the point is
/// published — so the required set, the optional set, the closed sets and the bounds
/// are read from `extension-points.json` rather than restated here. What this type
/// fixes is that a contribution is declared in this block and nowhere else, and that
/// it carries nothing outside the union of the rows the published points take.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Contribution {
    /// What to do, in the imperative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// A point the build publishes. One it does not is refused by name.
    pub at: String,
    /// Which family a check is narrowed to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// The technical half of a remedy, which must not lead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// What the answer must be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect: Option<super::Expect>,
    /// Recordings the check fails on, each with the constraint that fails there and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Vec<super::PluginExpectedFailure>>,
    /// The recorded response the check is proved against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixture: Option<String>,
    /// The check a remedy is for, which must be one this same plugin declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub r#for: Option<String>,
    /// Namespaced with the declaring plugin's id, always.
    pub id: String,
    /// Method and path on the plugin's own service.
    ///
    /// There is no field for a host, so a check cannot be pointed at another service,
    /// at the machine, or off it. A plugin wanting to say something about a service it
    /// did not install is asking to speak for somebody else's software.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<super::PluginRequest>,
    /// Which service the finding is about. Defaults to the plugin's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// How long a check may run, within the bounds the point declares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_s: Option<u32>,
    /// The one-line summary of what was checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Why this is worth checking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What a running copy copies, as its reading names it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "scope")]
#[non_exhaustive]
pub enum CopiedScope {
    /// Every service's configuration, plus lemonfiber's own and the stack.
    #[serde(rename = "whole_stack")]
    WholeStack,
    /// One named service's configuration alone.
    #[serde(rename = "service")]
    Service {
        /// The service whose configuration it copies.
        name: String,
    },
    /// An existing setup's own configuration.
    #[serde(rename = "existing")]
    Existing {
        /// The Compose project it copies, to the operator alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project: Option<String>,
        /// The host trees it copies, to the operator alone.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trees: Option<Vec<super::Tree>>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<CopiedScope, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for CopiedScope {
    const TAG: Option<&str> = Some("scope");
    const KNOWN: &[&str] = &["whole_stack", "service", "existing"];
}

/// Whether a copy is a backup or a restore.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CopyWhat {
    /// A backup, writing an archive.
    #[serde(rename = "backup")]
    Backup,
    /// A restore, writing an archive back.
    #[serde(rename = "restore")]
    Restore,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The backup or restore running on this machine now, or none.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CopyingReport {
    /// The copy running now, or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<super::RunningCopy>,
}

/// What changing a decision costs.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Cost {
    /// Applied with a restart of the services it affects, and nothing else moves.
    #[serde(rename = "cheap")]
    Cheap,
    /// Said and confirmed before it is applied: it may move data, invalidate library
    /// paths, or take a service away.
    #[serde(rename = "consequential")]
    Consequential,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One of the two counts the request service keeps, and what it has left.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Counted {
    /// How many the period allows. Absent where nothing limits them, which is a
    /// different answer from a limit of nought.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// How long the period is, in the words a household says it in — absent where
    /// the count runs from the beginning rather than over a window.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    /// How many more they may ask for. Absent where nothing limits them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<u32>,
    /// How many the period has already counted against them.
    pub used: u32,
}

/// How much of a traced series is here, season by season — the aggregate that turns a
/// single furthest stage into an answer about the whole. The counts are of parts someone
/// asked for; what nobody asked for is reported beside them, never folded in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Coverage {
    /// How many wanted parts are here, across every season.
    pub have: u64,
    /// Each season, in order.
    pub seasons: Vec<super::SeasonCoverage>,
    /// How many parts nobody asked for, across every season.
    pub unmonitored: u64,
    /// How many parts were asked for, across every season.
    pub wanted: u64,
}

/// What a thing a declaration covers is, read off where it was found.
///
/// Never off its name, since a stack may name a service `config`: one area can cover a
/// service, a file and a setting at once, each listed as what it is.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CoveredKind {
    /// A service the stack runs, which is not seeded and is observed rather than wired.
    #[serde(rename = "service")]
    Service,
    /// A file lemonfiber writes, which is not written on any run.
    #[serde(rename = "path")]
    Path,
    /// A setting, which `config set` refuses with the operator's reason.
    #[serde(rename = "setting")]
    Setting,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One thing a declaration covers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CoveredReport {
    /// What it is.
    pub kind: super::CoveredKind,
    /// Its name: a service's id, a file's place in the stack or the project, or a
    /// setting's key.
    pub name: String,
}

/// What a monitor lemonfiber provisions covers, which its tag names.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Covers {
    /// A service of the stack, by its id.
    #[serde(rename = "service")]
    Service(String),
    /// A household-facing entry point, by the id of the service it is.
    #[serde(rename = "entry-point")]
    EntryPoint(String),
    /// A job the stack runs on a schedule, by its id.
    #[serde(rename = "job")]
    Job(String),
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Covers, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Covers {
    const TAG: Option<&str> = None;
    const KNOWN: &[&str] = &["service", "entry-point", "job"];
}

/// One service whose container is created again before a start.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CreatedAgain {
    /// Whether it still runs: inside the network of one that stopped, so without a network
    /// since then. What it was doing is interrupted.
    pub running: bool,
    /// The service.
    pub service: String,
}

/// What granting one credential waiting for a grant came to, or would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialGiven {
    /// The name this reading goes by, which the grant takes as its yes.
    pub agreement: String,
    /// Whether the grant was given, rather than read or rehearsed.
    pub given: bool,
    /// The grant it gives.
    pub grant: super::CredentialGranted,
    /// The plugin's services that read the credential, restarted once it is handed over.
    pub restarts: Vec<String>,
    /// Why its services did not restart, where they did not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestarted: Option<String>,
}

/// A grant that ended, with what the plugin may still hold of it.
///
/// lemonfiber writes the plugin's entries again without the credential, and cannot take
/// back a copy the plugin's service already keeps in its own database or configuration;
/// replacing the credential is what does.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialGrantEnded {
    /// The grant it was.
    pub grant: super::CredentialGranted,
    /// Whether the plugin may still hold the credential, which it always may.
    pub held: bool,
    /// The command that replaces the credential, taking back any copy the plugin kept.
    pub rotate: String,
}

/// Whether a credential crosses to a third-party plugin.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CredentialGrantState {
    /// The operator granted it, and it crosses.
    #[serde(rename = "granted")]
    Granted,
    /// An ask or a secret of the plugin would carry it, or a service of the plugin fills the
    /// capability an operator's credential is handed for, and no grant lets it cross: it
    /// was declined, never asked, or the service whose credential it is came to be reached
    /// after the plugin's install or replaced the one its grant was given for.
    #[serde(rename = "waiting")]
    Waiting,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A credential granted to a third-party plugin, another service's or the operator's own,
/// named by the setting it is held under and never by its value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialGranted {
    /// The plugin's service whose ask a connection carries it for, or which fills the
    /// capability an operator's credential is handed for; absent on a grant a secret asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<String>,
    /// When the operator approved it, where the record says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<super::Instant>,
    /// The setting the credential is held under, as the inventory names it.
    pub credential: String,
    /// The capability of the plugin's own it was granted to fill, or the capability the
    /// plugin's service asks for.
    pub r#for: String,
    /// The service whose credential it is; absent on the operator's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// Whose credential it is: a service's, which `of` names, or the operator's own.
    pub owner: super::GrantOwner,
    /// The plugin it is granted to.
    pub plugin: String,
    /// Whether it is granted, or waits for the operator to grant it.
    pub state: super::CredentialGrantState,
}

/// One credential, described without being disclosed.
///
/// There is deliberately no value here, and no field a value could be put in later
/// without the change being visible in review.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialHeld {
    /// What is worth saying about this one, where anything is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub advisory: Option<String>,
    /// Everything that authenticates with it. Named individually, because a
    /// consumer left off this list is a consumer a rotation would silently strand.
    pub consumers: Vec<String>,
    /// A short likeness of the value, for telling two copies apart in a report.
    ///
    /// Absent where there is no value to take one of. Never reversible and never a
    /// proof — see [`fingerprint`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fingerprint: Option<String>,
    /// Whose line it is: the stack's own, or an installed plugin's, named.
    ///
    /// A different question from who produced it. A plugin's secret is minted by the
    /// service it belongs to like any other, and what the operator needs to know as well
    /// is that the service is one a plugin brought.
    pub from: super::ValueOrigin,
    /// Where the value lives, as a path or a description of one.
    pub location: String,
    /// What it is, in the operator's words — `Media server administrator password`.
    pub name: String,
    /// Who produced it.
    pub origin: super::Origin,
    /// The setting it is recorded under, which is a name and never a value.
    pub setting: String,
    /// Where it stands.
    pub state: super::CredentialState,
}

/// How far a rotation reached one consumer.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "reach")]
#[non_exhaustive]
pub enum CredentialReach {
    /// It now holds the replacement.
    #[serde(rename = "updated")]
    Updated,
    /// It will hold the replacement once one more thing happens, and that thing is
    /// named. A consumer reading the value out of a container's environment has it
    /// fixed at the moment the container was created, so recording a new one is
    /// only half of reaching it.
    #[serde(rename = "pending")]
    Pending {
        /// What still has to happen, written as the command that does it.
        detail: String,
    },
    /// It could not be updated. Named rather than dropped, because a consumer left
    /// holding the old value is the failure this list exists to surface.
    #[serde(rename = "failed")]
    Failed {
        /// Why it could not be.
        detail: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<CredentialReach, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for CredentialReach {
    const TAG: Option<&str> = Some("reach");
    const KNOWN: &[&str] = &["updated", "pending", "failed"];
}

/// What revoking one grant came to, or would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CredentialRevoked {
    /// The name this reading goes by, which the revoke takes as its yes.
    pub agreement: String,
    /// Whether the grant was ended, rather than read or rehearsed.
    pub ended: bool,
    /// The grant it ends.
    pub grant: super::CredentialGranted,
    /// Whether the plugin may still hold the credential, which it always may.
    pub held: bool,
    /// The plugin's services that read the credential, restarted once it is withdrawn.
    pub restarts: Vec<String>,
    /// The command that replaces the credential, taking back any copy the plugin kept.
    pub rotate: String,
    /// Why its services did not restart, where they did not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestarted: Option<String>,
}

/// Whose credential asked, as a client is told it.
///
/// Said rather than left to be inferred from which requests are permitted: a client
/// guessing a member from a missing read would guess wrong the day that read moves.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CredentialScope {
    /// The operator: the password's session, or the token printed at this machine.
    #[serde(rename = "operator")]
    Operator,
    /// A key that reads and acts on nothing.
    #[serde(rename = "read")]
    Read,
    /// A key that reads, and calls the actions the contract publishes for a key.
    #[serde(rename = "act")]
    Act,
    /// A household member: their own session, or a key scoped to them.
    #[serde(rename = "member")]
    Member,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where a credential stands, as far as lemonfiber can tell without spending it.
///
/// Six states rather than a boolean because the operator's next move differs for
/// each: an absent credential is one to supply, a stale one is one to prove, an
/// invalid one is one to replace, and the two rotation states exist so a run
/// interrupted half-way through a replacement is legible rather than mysterious.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CredentialState {
    /// Required by what this stack runs, and not supplied.
    #[serde(rename = "absent")]
    Absent,
    /// Present, and proven against the service it authenticates to.
    #[serde(rename = "active")]
    Active,
    /// Present, and never proven — or not proven since it was last written.
    #[serde(rename = "stale")]
    Stale,
    /// Present, and refused by the service the last time it was offered.
    #[serde(rename = "invalid")]
    Invalid,
    /// A replacement is being proven; the existing value is still the one in force.
    #[serde(rename = "rotating")]
    Rotating,
    /// Replaced. What is left is the old value, waiting to be destroyed.
    #[serde(rename = "superseded")]
    Superseded,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Whether a credential is taken.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum CredentialTaken {
    /// It is taken.
    #[serde(rename = "accepted")]
    Accepted,
    /// It is refused.
    #[serde(rename = "refused")]
    Refused {
        /// Why, in the tool's words.
        why: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<CredentialTaken, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for CredentialTaken {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["accepted", "refused"];
}

/// How much a service's absence costs.
///
/// Serialisable as well as readable, because it reaches an operator: a status
/// report that says a service is down without saying whether that matters
/// leaves them to guess, and the manifest already holds the answer.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Criticality {
    /// Its failure has consequences outside the machine.
    #[serde(rename = "critical")]
    Critical,
    /// The form does not work without it.
    #[serde(rename = "core")]
    Core,
    /// The form works, badly.
    #[serde(rename = "important")]
    Important,
    /// Makes things better.
    #[serde(rename = "enhancing")]
    Enhancing,
    /// Nice to have.
    #[serde(rename = "optional")]
    Optional,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One indexer a pass asked.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrossSeedIndexer {
    /// How it answered.
    pub answered: super::IndexerAnswered,
    /// The indexer, as the tool names it.
    pub name: String,
}

/// How a link was formed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CrossSeedLink {
    /// A hardlink, sharing the source's inode.
    #[serde(rename = "hardlink")]
    Hardlink,
    /// A symlink, where a hardlink could not form.
    #[serde(rename = "symlink")]
    Symlink,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One match a pass decided.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrossSeedMatch {
    /// What was decided.
    pub decision: super::MatchDecision,
    /// The tracker the match is on.
    pub tracker: String,
}

/// The last pass, or the one running.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrossSeedPass {
    /// Whether it was a dry run.
    pub dry_run: bool,
    /// When it ended, or none while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<super::Instant>,
    /// Each indexer it asked.
    pub indexers: Vec<super::CrossSeedIndexer>,
    /// When it started.
    pub started: super::Instant,
}

/// Cross-seeding, and what a cross-seed command did with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CrossSeedReport {
    /// Whether the torrent client takes the tool's credential.
    pub client: super::ClientStanding,
    /// Each indexer's credential.
    pub indexers: Vec<super::IndexerCredential>,
    /// Each local item that pass matched, and what it decided for each match.
    pub items: Vec<super::MatchedItem>,
    /// The last pass, or the one running; absent where none has run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<super::CrossSeedPass>,
    /// Whether the wiring is proved.
    pub proof: super::Proof,
    /// Whether this was a rehearsal: a pass asked adds nothing, and answers what it would.
    pub rehearsed: bool,
    /// What asking a pass came to; absent where none was asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub searched: Option<super::Searched>,
    /// Where it stands.
    pub state: super::CrossSeedState,
    /// The tool, by the service id it runs under.
    pub tool: String,
}

/// Where cross-seeding stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum CrossSeedState {
    /// The proof has not held.
    #[serde(rename = "unproven")]
    Unproven,
    /// Proved, with nothing else to say.
    #[serde(rename = "ready")]
    Ready,
    /// A pass is running.
    #[serde(rename = "searching")]
    Searching,
    /// The last pass added a match, seeding from the files on disk.
    #[serde(rename = "seeding")]
    Seeding,
    /// An indexer failed the last pass.
    #[serde(rename = "degraded")]
    Degraded,
    /// The last pass ended adding nothing.
    #[serde(rename = "no-match")]
    NoMatch,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The curator's own id for something it holds: text from minor 11, and the integer an adapter declaring a lower minor answers, asked back as it was answered.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CuratorId {
    /// The `Text` variant.
    Text(String),
    /// The `Integer` variant.
    Integer(i64),
}
