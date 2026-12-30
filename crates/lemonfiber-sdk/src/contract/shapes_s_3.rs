/// How the line is shared, and what that costs.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Sharing {
    /// What a spent cap is doing to the figures above, where one is spent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acting: Option<String>,
    /// Whether this run wrote the limits to the clients or only read them.
    pub applied: bool,
    /// The monthly cap, where one was declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cap: Option<super::Cap>,
    /// What the line was measured to carry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capacity: Option<super::Capacity>,
    /// What is worth knowing about that reading before trusting it.
    pub cautions: Vec<String>,
    /// What each download client was asked and what it is doing about it.
    pub clients: Vec<super::Holding>,
    /// The download limit.
    pub down: super::BandwidthReading,
    /// What that means for the household.
    pub means: String,
    /// What the stack itself moved this month.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metered: Option<super::Metered>,
    /// What throttling the upload costs, where an upload limit is in force.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratio: Option<String>,
    /// Where the month stands against it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reached: Option<super::Reached>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// The override, where one is running or has just run out.
    pub respite: super::RespiteStanding,
    /// What the override amounts to, in words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub respite_says: Option<String>,
    /// Where the line stands.
    pub restraint: super::Restraint,
    /// The household's hours, where any were declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rhythm: Option<super::Rhythm>,
    /// What is outside every limit here.
    pub untouched: Vec<String>,
    /// The upload limit, which is declared apart and defaults lower.
    pub up: super::BandwidthReading,
    /// The zone the clients read those hours in, where the stack says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

/// How far a claim has been shown.
///
/// The four the vocabulary's own states name. `Claimed` is not a weaker
/// `Demonstrated`: it is what a declaration is before anything has asked the service,
/// which is a fact about this moment rather than about the service.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Shown {
    /// A service declares it, and nothing has asked the service yet.
    #[serde(rename = "claimed")]
    Claimed,
    /// The probes ran and passed against the evidence the report names.
    ///
    /// Which is not the same claim in each case, and the report is where the two are
    /// told apart: a recording that answers is evidence about a moment somebody wrote
    /// down, and a service that answers is evidence about the service. This word alone
    /// does not distinguish them and must not be read as though it did.
    #[serde(rename = "demonstrated")]
    Demonstrated,
    /// The probes could not be run. The claim stands unverified and is not met.
    #[serde(rename = "unproven")]
    Unproven,
    /// The probes ran and failed. The claim is false.
    #[serde(rename = "refuted")]
    Refuted,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A code to sign in by, or the sign-in by a code still waiting.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SignInCode {
    /// Where the member approves the code, where one was just asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approve_at: Option<String>,
    /// The code the member enters where they approve it, where one was just asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// When the code lapses.
    pub lapses_at: super::Instant,
    /// The handle that finishes signing in by the code.
    pub waiting: String,
}

impl std::fmt::Debug for SignInCode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SignInCode")
            .field("approve_at", &self.approve_at)
            .field("lapses_at", &self.lapses_at)
            .finish_non_exhaustive()
    }
}

/// What signing out came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SignedOut {
    /// Whether a session this run held was ended.
    pub ended: bool,
}

/// Who a plugin's images are named as signed by: a key or a keyless identity.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Signer {
    /// A P-256 public key, as SPKI PEM, checked by its signature alone.
    Shape1(Box<super::SignerShape1>),
    /// A Sigstore keyless identity: the OIDC issuer, the certificate subject it issued
    /// to, and the source repository the certificate names the build as running in.
    Shape2(Box<super::SignerShape2>),
}

/// A P-256 public key, as SPKI PEM, checked by its signature alone.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SignerShape1 {
    /// The key, PEM-armoured.
    pub pem: String,
}

/// A Sigstore keyless identity: the OIDC issuer, the certificate subject it issued
/// to, and the source repository the certificate names the build as running in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SignerShape2 {
    /// The OIDC issuer.
    pub issuer: String,
    /// The source repository the certificate names, as it writes it.
    pub repository: String,
    /// The subject the certificate names.
    pub subject: String,
}

/// Where people make their account, while nobody can be invited: the media server the
/// household watches from holds none of the accounts lemonfiber makes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SignsInItself {
    /// The address a person opens, or nothing where this machine has none they could arrive
    /// at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Which media server it is, that people sign in there with an account made in it, and
    /// what becomes of the accounts there already are.
    pub said: String,
}

/// Everything the dashboard shows at one moment.
///
/// Each source's panel is filled or marked unavailable on its own, so one dead
/// source degrades one region rather than the screen. The surface builds this from
/// what it gathered; the standing is read from the same facts so it cannot
/// disagree with the panels.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    /// What the operator has been told, newest first: what is owed them where a
    /// channel is refusing, then what has already been said.
    pub alerts: Vec<super::Alert>,
    /// The one address to hand somebody who lives here.
    ///
    /// On the screen rather than only behind a question, because the operator who
    /// needs it is not the one who thought to ask: they have just been asked "what
    /// do I open?" by somebody in the next room. Built from the same reading as the
    /// panels beside it, so the screen and `front-door` cannot name different doors.
    pub door: super::PanelFrontDoorReport,
    /// Every download client the stack runs, and whether each is paused.
    pub downloaders: super::PanelArrayOfDownloader,
    /// The one-line health summary — the same computation every other surface
    /// uses, so no two of them can grade the same stack differently.
    ///
    /// Always present, unlike the panels: a stack that could not be reached has a
    /// summary, and it says `unknown`. An absent summary would leave the operator
    /// to infer health from a blank space, which is the one reading this must never
    /// be open to.
    pub health: super::HealthSummary,
    /// What the household has asked for that is not moving.
    ///
    /// On the screen rather than only behind a question, for the reason the door
    /// beside it is: a request waiting on a decision or failed after one is waiting
    /// on the operator, and an operator who has to think to ask is one who finds out
    /// when somebody comes to complain.
    pub household: super::PanelHouseholdReport,
    /// The per-service queues.
    pub queue: super::PanelArrayOfQueue,
    /// Each run-and-exit service, with how its last run ended.
    pub scheduled: Vec<super::ScheduledService>,
    /// Every service and what it is doing.
    pub services: super::PanelArrayOfService,
    /// The storage picture.
    pub storage: super::PanelStorage,
    /// What in the pipeline has stopped, worst first — assessed across the
    /// download clients and the curators together, because the failure that matters
    /// most is invisible inside either.
    pub stuck: Vec<super::Stuck>,
    /// Whether the screen itself can be trusted to be current.
    pub telemetry: super::Telemetry,
    /// The active transfers.
    pub transfers: super::PanelArrayOfTransfer,
    /// The VPN, or `None` where no VPN is configured and the panel is omitted
    /// rather than shown permanently red.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vpn: Option<super::PanelVpn>,
}

/// What sort of thing one line of a manifest is.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Sort {
    /// A container the engine is holding.
    #[serde(rename = "container")]
    Container,
    /// A network the containers were on.
    #[serde(rename = "network")]
    Network,
    /// An image that was pulled.
    #[serde(rename = "image")]
    Image,
    /// A directory or file on this machine.
    #[serde(rename = "path")]
    Path,
    /// A job this machine keeps running for lemonfiber.
    #[serde(rename = "job")]
    Job,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where a figure for the line came from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Source {
    /// The operator gave it, presumably off the plan they pay for.
    #[serde(rename = "declared")]
    Declared,
    /// The fastest the stack has been seen to move, which is what it achieved
    /// rather than what the line is sold as.
    #[serde(rename = "observed")]
    Observed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What one line of the accounting is about.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "of")]
#[non_exhaustive]
pub enum SpaceCategory {
    /// One directory beneath the data root, named as the operator named it.
    ///
    /// Per directory rather than one figure for the library, because several
    /// libraries commonly share a volume and "the library is large" tells nobody
    /// which of them is growing.
    #[serde(rename = "tree")]
    Tree {
        /// The `name` field.
        name: String,
    },
    /// What the download clients still have to write.
    #[serde(rename = "landing")]
    Landing,
    /// Completed downloads the client is still seeding.
    #[serde(rename = "seeding")]
    Seeding,
    /// Downloads on disk that no service ever took.
    #[serde(rename = "orphaned")]
    Orphaned,
    /// Archives whose extracted contents sit beside them.
    #[serde(rename = "extracted")]
    Extracted,
    /// The services' own configuration and databases.
    #[serde(rename = "services")]
    Services,
    /// What the operator said to leave alone.
    #[serde(rename = "unmanaged")]
    Unmanaged,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SpaceCategory, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SpaceCategory {
    const TAG: Option<&str> = Some("of");
    const KNOWN: &[&str] = &[
        "tree",
        "landing",
        "seeding",
        "orphaned",
        "extracted",
        "services",
        "unmanaged",
    ];
}

/// Something a cleanup could not take.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SpaceLeft {
    /// Where it is.
    pub at: String,
    /// What the platform said, verbatim.
    pub why: String,
}

/// A stack file the operator edited, preserved rather than overwritten, with the
/// change an upgrade would make shown against it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackEdit {
    /// The lines that differ between the operator's file and what lemonfiber would
    /// write — theirs marked `-`, lemonfiber's `+`, the matching head and tail left
    /// out. Empty where the two differ only in ways `lines` does not see.
    pub diff: String,
    /// The file's path within the stack directory.
    pub path: String,
}

/// A part of the stack that the plain Compose words alone do not bring up as lemonfiber
/// does, and why.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackException {
    /// Why, in the operator's words.
    pub because: String,
    /// The part, by its id.
    pub part: String,
}

/// A move in place this run took, or tried to take and could not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackMoveTaken {
    /// The version it was installed at, where it is updated to this build's copy rather than
    /// moved in place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The plugin the bundle installs.
    pub plugin: String,
    /// The stack's own service it took, or would have taken, the place of.
    pub service: String,
    /// Whether the plugin now runs in the service's place, at this build's copy.
    pub taken: bool,
    /// Why it was not taken, where it was not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// A download provider a profile can depend on.
///
/// Serialisable as well as readable, for the same reason [`Criticality`] is: it
/// reaches an operator. A profile left out of a closure is only half reported
/// without the provider it wanted.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum StackProtocol {
    /// Needs a Usenet provider.
    #[serde(rename = "usenet")]
    Usenet,
    /// Needs a VPN and a torrent client.
    #[serde(rename = "torrent")]
    Torrent,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// How this stack runs without lemonfiber.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackReport {
    /// The `.env` file beside it.
    pub env: String,
    /// Every part the words alone do not bring up as lemonfiber does. Empty where there
    /// is none.
    pub exceptions: Vec<super::StackException>,
    /// How any action is run without a question being put.
    pub non_interactive: super::NonInteractive,
    /// The `docker compose` words that bring the stack up with no lemonfiber running, as
    /// lemonfiber's own start would run them.
    pub plain_up: Vec<String>,
    /// The directory the Compose project is written to.
    pub project: String,
    /// Whether this machine runs the stack this build ships or the operator's own.
    pub source: super::StackSource,
}

/// Which stack this machine runs.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum StackSource {
    /// The stack this build ships.
    #[serde(rename = "bundled")]
    Bundled,
    /// The operator's own stack directory, by its path.
    #[serde(rename = "own")]
    Own(String),
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<StackSource, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for StackSource {
    const TAG: Option<&str> = None;
    const KNOWN: &[&str] = &["bundled", "own"];
}

/// What the web API composes its routes and its answers from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackStanding {
    /// Whether household members may mint keys for themselves.
    pub members_mint: bool,
    /// The origin a browser plays a title from, which the page's policy allows, where
    /// the core knows one: built from the stack's front door, never from a request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plays_from: Option<super::PlayOrigin>,
    /// Each operation a command asks that its contract gained after its first minor and
    /// the service asked for it declares, as `capability@major/operation`.
    pub reaches: Vec<String>,
    /// The stack's own identifier, the one pairing material carries; absent where this
    /// machine has nowhere to keep one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack: Option<String>,
    /// Each of a household member's own acts a service carrying a mark stalls, by the core
    /// capability it fills, until the mark is cleared.
    pub stalled: Vec<super::MemberAct>,
    /// Each setting that is off on this machine and without which a command is refused or
    /// a household member's browser is not woken.
    pub switched_off: Vec<String>,
    /// Whether a way to be told is configured.
    pub told: bool,
    /// Each action this machine is not set up for, and why: read where the standing is
    /// asked for with it, and empty otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unready: Option<Vec<super::Unready>>,
    /// Whether a phone's push endpoint is waiting to be woken.
    pub waiting: bool,
}

/// What updating the stack would change, or what a run of it came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackUpdateReport {
    /// What became of each service the run reached, in the order it reached them.
    pub applied: Vec<super::UpdateApplied>,
    /// Whether the update makes a backup before anything moves, or would once confirmed:
    /// everything running stops for as long as that takes.
    pub backs_up: bool,
    /// Where the backup taken before anything moved was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    /// What the release that brought these pins changed.
    ///
    /// The stack this would move to is the one this build carries, and the release
    /// that carried this build is what says why it moved. An operator weighing a
    /// stack update is weighing that, and being shown only which image numbers go up
    /// is being shown the arithmetic rather than the reason.
    pub changelog: super::Notes,
    /// What would move, and what taking each step means.
    pub changes: Vec<super::UpdateChange>,
    /// Each claim it asked, as a seed reports one: a part somebody else holds reads as
    /// refused and was left running. On a rehearsal, each claim it would ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Vec<super::Wiring>>,
    /// Whether the steps were agreed to, or only shown.
    pub confirmed: bool,
    /// Each of lemonfiber's own guards this run moved onto its plugin or brought to this
    /// release's copy of it, or would once confirmed, for good and with no yes of its own; one it could not move stays on
    /// offer and says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<Vec<super::StackMoveTaken>>,
    /// Why the stack is not as the run found it, where it is not.
    ///
    /// Two runs end that way and an operator has the same thing to do about either:
    /// one that met a service which would not come back and stopped there, and one
    /// where every step succeeded and the stack would not start again afterwards.
    /// The second is not a failure of the update — `state` still says `Updated`,
    /// because it is — but the stack came down for the capture and something has to
    /// say that it is still down.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halted: Option<String>,
    /// Each service a change moves that the stack holds back, so the run moved none of
    /// them: each stays a change the next update offers, and its first start runs it on
    /// the release it is pinned to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Vec<String>>,
    /// What the download clients are still working on, named so an operator can
    /// tell whether the thing they have been waiting for is among them.
    pub in_flight: Vec<String>,
    /// Each download the run interrupted, as it was asked to, named as `in_flight` names
    /// one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupted: Option<Vec<String>>,
    /// Each running service the update stops and starts again, counted in [`Self::offer`]: every
    /// one while its backup is made, the updated ones among them, and where it makes none each a
    /// move in place takes the place of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupts: Option<Vec<String>>,
    /// Each service the run had to start and stopped again, since it did not run before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_stopped: Option<Vec<String>>,
    /// Each move in place and each update of a plugin this run took, or tried to take and
    /// could not, with why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Vec<super::StackMoveTaken>>,
    /// Each part this release installs as a plugin that the stack still runs as its own
    /// service after this run, a move in place on offer, and each plugin still installed at
    /// another copy than this release's, an update of it on offer: a confirmed update takes
    /// both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<Vec<super::MoveOffered>>,
    /// The offer this answers: every step, from the release each service stands on to
    /// the one it would move to, and each service the update stops, named so that an update
    /// carrying it back takes those steps and stops those services or is refused.
    pub offer: String,
    /// Each proof owed a service it started, with what asking it came to; on a rehearsal,
    /// each it would ask, with nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proved: Option<Vec<super::PluginProving>>,
    /// The one of [`Self::interrupts`] that answers at the household's names, where one does:
    /// none of them answers while it is stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
    /// Where the container engine keeps what the run pulled, as read before the pull:
    /// nothing for a run that pulled nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pulled_into: Option<super::Room>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Stack files the operator had edited, left as they set them rather than
    /// overwritten with this build's own, each with the change that was held back.
    pub stack_edits: Vec<super::StackEdit>,
    /// The one word the run comes to.
    pub state: super::UpdateState,
    /// Each service the run stopped for the backup that its last start did not bring back,
    /// since the stack holds it back, with why: what it waits for, a proof owed it that did
    /// not hold, or that no fence or no egress can be written for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stayed_down: Option<Vec<super::SubstitutionUnran>>,
    /// Every service it started that was stopped again because a proof owed it did not
    /// hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Vec<String>>,
    /// Why the proofs owed the services it started could not be asked, or what they came
    /// to could not be kept, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unasked: Option<String>,
    /// Each part lemonfiber's record says it holds whose holder it could not check, left
    /// running.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchecked: Option<Vec<super::Unchecked>>,
    /// Each part it could not claim, stopped again unless `unstopped` names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unclaimed: Option<Vec<super::Unclaimed>>,
    /// Each step after the act that did not come through, with why and what to do about it. The
    /// act held and is not undone for it. Absent where every such step came through, where the
    /// act owed none, and on a rehearsal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Vec<super::Unsettled>>,
    /// Every service it started that a claim or a proof did not hold for and that could
    /// not be stopped again, each with why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unstopped: Option<Vec<super::Unstopped>>,
    /// The operator's overlay and every service it changes, where there is one: merged
    /// over the project this run would start, and held to nothing lemonfiber vets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unvetted: Option<super::Unvetted>,
}

/// A stage in an item's journey, ordered from "nobody asked for it" to "playable". The
/// declaration order is the pipeline order, so one stage compares less than a later one.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Stage {
    /// Nobody has asked for it — no \*arr is monitoring it.
    #[serde(rename = "not-monitored")]
    NotMonitored,
    /// Monitored, waiting to be searched for.
    #[serde(rename = "monitored")]
    Monitored,
    /// A search is running.
    #[serde(rename = "searching")]
    Searching,
    /// Releases were found by an indexer.
    #[serde(rename = "found")]
    Found,
    /// A release was sent to the download client.
    #[serde(rename = "grabbed")]
    Grabbed,
    /// The download is in progress.
    #[serde(rename = "downloading")]
    Downloading,
    /// The download finished.
    #[serde(rename = "downloaded")]
    Downloaded,
    /// The \*arr is importing it to the library.
    #[serde(rename = "importing")]
    Importing,
    /// It was imported to the library on disk.
    #[serde(rename = "imported")]
    Imported,
    /// It is visible and playable in the media server.
    #[serde(rename = "available")]
    Available,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Why an item is not moving.
///
/// Ordered by how much of the operator's attention each deserves, worst first, so
/// a summary that leads with the worst category needs no second ranking.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Stall {
    /// Fetched over and over: import is failing silently and being retried, which
    /// spends bandwidth and Usenet allowance indefinitely while looking normal.
    #[serde(rename = "redownload-loop")]
    RedownloadLoop,
    /// The same item has failed to import more than once. Structural — it will not
    /// resolve itself.
    #[serde(rename = "repeated-import-failure")]
    RepeatedImportFailure,
    /// Downloaded successfully and never imported. The failure nobody owns: the
    /// client considers it finished, the curator never picked it up, and from each
    /// service's own perspective there is nothing wrong.
    #[serde(rename = "completed-not-imported")]
    CompletedNotImported,
    /// On disk, and no curator knows about it.
    #[serde(rename = "orphaned")]
    Orphaned,
    /// No progress at all beyond the threshold.
    #[serde(rename = "stalled-download")]
    StalledDownload,
    /// Monitored, never grabbed — nothing matched, or the indexers are answering
    /// with nothing.
    #[serde(rename = "waiting-indefinitely")]
    WaitingIndefinitely,
    /// Moving, but slowly enough to be worth knowing about. Deliberately its own
    /// category rather than a stall: something still arriving needs patience, not
    /// intervention, and reporting the two alike is how a queue check gets muted.
    #[serde(rename = "slow")]
    Slow,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One of a household member's own acts not working right now, and what they are told.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StalledAct {
    /// The act.
    pub act: super::MemberAct,
    /// That it is not working right now and whoever runs the house has been told, with
    /// what the member can do, in the household's words.
    pub obstacle: super::Obstacle,
}

/// Where a proposed change stands once it has been read against what is in force.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Stance {
    /// The setting already holds what was asked for. Nothing to apply, nothing to
    /// confirm, and the file is not touched — a write of the same value would move
    /// the file's own timestamp and read afterwards as an edit somebody made.
    #[serde(rename = "unchanged")]
    Unchanged,
    /// Staged and not applied: nothing has been written. Either it is consequential
    /// and nobody has said yes to it yet, or it was rehearsed.
    ///
    /// The default, because nothing having happened yet is what every act starts as,
    /// and a report built and not filled in should say that rather than claim it acted.
    #[serde(rename = "pending")]
    Pending,
    /// Turned away. It cannot be applied safely, the file is exactly as it was, and
    /// the refusal says why.
    #[serde(rename = "blocked")]
    Blocked,
    /// Written.
    #[serde(rename = "applied")]
    Applied,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One Compose project on this machine that is not lemonfiber's.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StandingReport {
    /// The Compose project name.
    pub project: String,
    /// Its containers, by service name.
    pub services: Vec<super::OccupantReport>,
}

/// Where a title a member's search found stands in the house.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Stands {
    /// All of it is here.
    #[serde(rename = "here")]
    Here,
    /// Some of it is here, and the rest may be asked for.
    #[serde(rename = "partly-here")]
    PartlyHere,
    /// Somebody asked for it and it is coming.
    #[serde(rename = "on-its-way")]
    OnItsWay,
    /// It may be asked for.
    #[serde(rename = "askable")]
    Askable,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Work that outlives the request that started it: its name, and what it was.
///
/// The action is carried beside the name because a client holding several has to
/// tell them apart, and asking it to remember which name it gave which request is
/// asking it to keep a second copy of what this already knows.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Started {
    /// The action that was asked for, as it was named.
    pub action: String,
    /// The name to ask what became of this work by.
    pub job: String,
}

/// What each service is doing, and what that adds up to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StatusReport {
    /// The forms the running services are up for, in the order the stack declares them.
    ///
    /// Read from the whole stack whichever forms were asked about. A form counts while
    /// every service it holds has been started and none has been stopped, and one
    /// wholly inside a broader form that counts is left out. Each service names the ones
    /// it is running for.
    pub active_forms: Vec<String>,
    /// What the services amount to, as one word.
    ///
    /// For the whole stack, counted over what the active forms hold and whatever else
    /// is there, so a stack running part of itself on purpose reads as active. With no
    /// form up, and for the forms asked about, counted over every service listed.
    pub condition: super::Condition,
    /// How long each way of acting on these services takes them away for.
    ///
    /// Here so that a surface can say it before it asks the operator to confirm,
    /// which is the only moment saying it is any use.
    pub disturbs: super::Disturbances,
    /// What those forms left out for want of a configured provider, service by service.
    ///
    /// Beside the services rather than among them: a service filtered out is the
    /// configuration being honoured, not a service that did not start.
    pub filtered: Vec<super::Filtered>,
    /// The forms asked about; empty means the whole stack was.
    pub forms: Vec<String>,
    /// Each mark a proof owed a service that did not hold left on it, those left running
    /// first: whether the service was stopped again or left running and why, with each
    /// such proof and what it came to.
    ///
    /// Beside the services, as what waits is, because a service stopped again may have no
    /// container to be listed by.
    pub marked: Vec<super::PluginMark>,
    /// Each run-and-exit service, with how its last run ended.
    ///
    /// Apart from the services, which are kept running: one of these has a container
    /// only while a run of it is going, and its health is the exit of its last run.
    pub scheduled: Vec<super::ScheduledService>,
    /// Each service, worst first.
    ///
    /// A service the active forms filtered out is listed only while it is there; one
    /// that is not is in `filtered` and nowhere else.
    pub services: Vec<super::Service>,
    /// The containers running under this project that the stack never declared.
    ///
    /// Kept apart from the services rather than mixed in with them, because what is
    /// known about each is different: a service has a profile, a criticality and a
    /// description, and one of these has a name and a state and nothing else. Shown
    /// all the same — something running under this project's name that lemonfiber did
    /// not put there is the operator's business whether or not lemonfiber understands
    /// it.
    pub undeclared: Vec<super::Undeclared>,
    /// The services held back until the operator gives what they need to start, each
    /// with what it waits for and never a value.
    ///
    /// Beside the services, as what was filtered is: one that is not there is listed
    /// here and nowhere else, because it is waiting rather than failing to start.
    pub waiting: Vec<super::Waiting>,
}

/// What one step of a recipe came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum StepCame {
    /// It was answered with what it should be, and took what it captures.
    #[serde(rename = "answered")]
    Answered,
    /// Its guard did not hold, so it was not made.
    #[serde(rename = "skipped")]
    Skipped,
    /// An earlier step did not come to what it should, so this one was not made.
    #[serde(rename = "not-reached")]
    NotReached,
    /// Nothing answered it.
    #[serde(rename = "unreachable")]
    Unreachable,
    /// It was not sent: its host stands for an address not out on the internet, or
    /// could not be resolved.
    #[serde(rename = "refused")]
    Refused,
    /// It was not sent: a value it carries may not go where it was going.
    #[serde(rename = "withheld")]
    Withheld,
    /// It was not sent: the operator refused its host, or one a step it depends on calls,
    /// so nothing was asked.
    #[serde(rename = "declined")]
    Declined,
    /// It was answered with something other than what it expects.
    #[serde(rename = "unexpected")]
    Unexpected,
    /// Its answer held nothing where a capture reads.
    #[serde(rename = "uncaptured")]
    Uncaptured,
    /// Its answer was larger than any answer a recipe reads.
    #[serde(rename = "oversized")]
    Oversized,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A run of a service on its schedule that went on after a stop, which does not reach it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StillGoing {
    /// The service it is a run of.
    pub service: String,
    /// The command that ends it before it ends by itself.
    pub stop: String,
}

/// A walkthrough that stopped: where, why, what the services were saying, and what to do.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stopped {
    /// What the services involved were saying at the time, shown inline rather than left
    /// for the operator to go and find — a fault report they have to research is a fault
    /// report they abandon.
    pub logs: Vec<String>,
    /// Why.
    pub reason: super::Reason,
    /// The one thing to try.
    pub remedy: String,
    /// The step it stopped at.
    pub step: super::WalkthroughStep,
}

/// The storage picture: what is free, when it runs out, and whether imports link.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Storage {
    /// Bytes free on the volume the services keep their configuration and databases
    /// on, which fills apart from the data volume where the two are different disks
    /// and stops every service when it does. A [`Reading`] for the same reason.
    pub config_free: super::DashboardReading,
    /// The time until the disk fills at the current rate of the queue draining
    /// onto it, or `None` where it is not projected to fill.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exhaustion: Option<super::Duration>,
    /// Bytes free on the data volume — a [`Reading`], since a volume that could
    /// not be read this refresh must not render as zero free.
    pub free: super::DashboardReading,
    /// Whether imports are linking or copying.
    pub hardlink: super::Hardlink,
}
