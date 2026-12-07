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
    /// Each setting a command is refused without that is off on this machine.
    pub switched_off: Vec<String>,
    /// Whether a way to be told is configured.
    pub told: bool,
    /// Whether a phone's push endpoint is waiting to be woken.
    pub waiting: bool,
}

/// What updating the stack would change, or what a run of it came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StackUpdateReport {
    /// What became of each service the run reached, in the order it reached them.
    pub applied: Vec<super::UpdateApplied>,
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
    /// Whether the steps were agreed to, or only shown.
    pub confirmed: bool,
    /// Each of lemonfiber's own guards this run moved onto its plugin, or would move once
    /// confirmed, for good and with no yes of its own; one it could not move stays on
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
    /// What the download clients are still working on, named so an operator can
    /// tell whether the thing they have been waiting for is among them.
    pub in_flight: Vec<String>,
    /// Each move in place this run took, or tried to take and could not, with why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Vec<super::StackMoveTaken>>,
    /// Each part this release installs as a plugin that the stack still runs as its own
    /// service after this run: a move in place on offer, which a confirmed update takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves: Option<Vec<super::MoveOffered>>,
    /// The offer this answers: every step, from the release each service stands on to
    /// the one it would move to, named so that an update carrying it back takes those
    /// steps or is refused.
    pub offer: String,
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

/// What testing a data location for hardlinks found.
///
/// Tested on the location itself where it exists, and otherwise on the deepest parent
/// that does, which is named so that a result read off a parent is never shown as the
/// location's own.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "found")]
#[non_exhaustive]
pub enum StorageFinding {
    /// It hardlinks, so imports are instant and cost no extra disk.
    #[serde(rename = "links")]
    Links {
        /// The parent the test ran on, where the location did not exist yet.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        inferred_from: Option<String>,
    },
    /// It works but cannot hardlink, so every import is a copy.
    #[serde(rename = "copy-only")]
    CopyOnly {
        /// The filesystem's reason, where it has one that can be named.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        limitation: Option<String>,
    },
    /// It could not be tested, with the platform's words for why.
    #[serde(rename = "untested")]
    Untested {
        /// Why the test could not run.
        reason: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<StorageFinding, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for StorageFinding {
    const TAG: Option<&str> = Some("found");
    const KNOWN: &[&str] = &["links", "copy-only", "untested"];
}

/// Everything lemonfiber keeps on this machine, and what became of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stored {
    /// What is on this machine that is not lemonfiber's to keep or remove.
    pub beside: Vec<super::StoredBeside>,
    /// Each thing kept, configuration first and then what can be made again.
    pub kept: Vec<super::Kept>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Whether this run removed any of it.
    pub removal: super::StoredRemoval,
    /// The two directories all of it lives under.
    pub roots: Vec<super::Root>,
}

/// Something on this machine that lemonfiber neither keeps nor removes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoredBeside {
    /// What it is.
    pub what: String,
    /// Whose it is, and why it is not lemonfiber's to take away.
    pub why: String,
}

/// Something a removal could not take away.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoredLeft {
    /// The path that is still there.
    pub at: String,
    /// What the machine said about it, so it can be finished by hand.
    pub why: String,
}

/// Whether anything was removed on this run, and what became of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum StoredRemoval {
    /// Nobody asked. This is a listing.
    #[serde(rename = "not-asked")]
    NotAsked,
    /// Asked for without the agreement it takes, so nothing was touched.
    #[serde(rename = "unconfirmed")]
    Unconfirmed,
    /// Carried out.
    #[serde(rename = "done")]
    Done {
        /// The directories that are gone.
        gone: Vec<String>,
        /// What could not be removed, each with the reason.
        left: Vec<super::StoredLeft>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<StoredRemoval, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for StoredRemoval {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["not-asked", "unconfirmed", "done"];
}

/// Why playback here is likely to struggle, whatever app the household installs.
///
/// Present only where the preset in force asks for transcoding this platform cannot
/// do in hardware. It belongs to the guidance rather than to any one device: the
/// preset and the platform decide it between them, and every device in the table
/// meets it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Straining {
    /// What that preset asks of this machine, and what playback does where this
    /// machine cannot give it.
    pub caution: String,
    /// What makes it stop.
    pub instead: String,
    /// The preset in force, under the name it was chosen by.
    pub preset: String,
}

/// Which stream a log line arrived on.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Stream {
    /// Standard output.
    #[serde(rename = "stdout")]
    Stdout,
    /// Standard error.
    #[serde(rename = "stderr")]
    Stderr,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One thing that is wrong, and why.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stuck {
    /// What the service said was blocking it, in its own words, where it said
    /// anything. A permission denial from an import log is worth more than any
    /// interpretation of it, and it is the difference between "stuck" and
    /// something an operator can fix.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocking: Option<String>,
    /// How long it has been that way, in seconds — what turns "stuck" into a
    /// sentence an operator can weigh.
    pub held_for: u64,
    /// How many items this stands for. One in the ordinary case; more where they
    /// share a cause and the cause is what is wrong — twenty downloads stopped by
    /// a full disk are one thing to fix, and twenty alerts about it are how an
    /// operator learns to mute the queue check.
    pub items: u64,
    /// Which item — or, where several share one cause, that cause.
    pub name: String,
    /// What is wrong with it.
    pub stall: super::Stall,
}

/// One stuck item queue health found, named so it links straight to its own trace.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StuckEntry {
    /// The curator whose queue is holding it.
    pub service: String,
    /// The stage its download is stuck at.
    pub stage: super::Stage,
    /// The item's title — the term a `trace` searches by.
    pub title: String,
}

/// The items whose downloads are stuck, across the curators — the landing point for "N
/// items stuck" that queue health reports, each entry naming the item so the operator
/// goes straight to its per-item trace rather than to a count to investigate.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StuckReport {
    /// Whether a curator's queue could not be read, so the list may be short — reported
    /// rather than read as "nothing stuck", the same honesty a trace keeps.
    pub incomplete: bool,
    /// The stuck items, each linkable to its trace.
    pub items: Vec<super::StuckEntry>,
}

/// One service standing in for another, worked out before anything is written.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Substitution {
    /// Every service that asks for it, so the reach of the change is visible.
    pub asked_by: Vec<String>,
    /// The capability whose filler changes.
    pub capability: String,
    /// Each kind of thing the part it stops holds that its replacement is not carried,
    /// read from what each contract declares its filler holds.
    pub leaves_behind: Vec<super::LeftBehind>,
    /// What this would leave with nothing filling it, each naming what asked.
    ///
    /// The one thing an operator cannot find out afterwards. A service filling two
    /// capabilities is replaced for one of them, and the other stops being filled —
    /// which is a working stack becoming a broken one, on a change that reads as
    /// swapping like for like.
    pub leaves_unfilled: Vec<super::Unfilled>,
    /// What would fill it.
    pub now: String,
    /// The setting the change writes.
    pub setting: String,
    /// Each part the change brings back to its form, started again.
    pub starts: Vec<String>,
    /// Each part the change takes out of its form, stopped with its configuration and
    /// data kept where they are.
    pub stops: Vec<String>,
    /// What fills it now, where anything does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// What the operator said about the choice, where they said anything.
    ///
    /// Read back as the choice's own `why` wherever the choice is read, and absent
    /// where nothing was said: nothing supplies a reason on the operator's behalf.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What substituting one service for another would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubstitutionReport {
    /// What this reading names itself, so a choice answering it can say which reading
    /// it answered.
    ///
    /// Named part by part — the choice itself, what fills the capability now, what asks
    /// for it, and what the change would leave unfilled — so a choice refused because the
    /// wiring moved is told which of those moved.
    pub agreement: String,
    /// Whether it was written, or only worked out.
    ///
    /// A run that only says what it would do writes nothing and reports the same
    /// answer, so the two are told apart here rather than by the caller remembering
    /// which flags it passed.
    pub applied: bool,
    /// Each of lemonfiber's own guards this act moved onto its plugin after its own
    /// change, or on a reading would move, for good and with no yes of its own; one it
    /// could not move stays on offer and says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<Vec<super::StackMoveTaken>>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// The change itself, and what it would leave with nothing filling it.
    pub substitution: super::Substitution,
    /// Each part the change was to stop or start and could not, and each service it
    /// brought up that did not become healthy or answer, with why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unran: Option<Vec<super::SubstitutionUnran>>,
    /// The operator's overlay and every service it changes, where there is one: merged
    /// over the project this choice would write, and held to nothing lemonfiber vets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unvetted: Option<super::Unvetted>,
}

/// A part a substitution was to stop or start and could not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubstitutionUnran {
    /// Why it was not.
    pub because: String,
    /// The part's service.
    pub service: String,
}

/// What a member's flag of a subtitle came to, in the household's words alone.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleFlagReport {
    /// What came of the flag.
    pub flagged: super::SubtitleFlagging,
    /// The title or episode, by the identifier the shelf lists it under.
    pub id: String,
    /// The subtitle's language as the flag named it: an ISO 639-1 code, or the name of one
    /// of the household's subtitle languages.
    pub language: String,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
}

/// What came of a member's flag of a subtitle.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SubtitleFlagging {
    /// The subtitle was removed and another is being looked for.
    #[serde(rename = "looking")]
    Looking,
    /// No subtitle was placed for the title in that language.
    #[serde(rename = "none-placed")]
    NonePlaced,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The household's subtitle languages as a member is offered them: each by its name alone,
/// most wanted first.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleLanguagesReport {
    /// Each language's name in English, most wanted first; empty where none is wanted.
    pub languages: Vec<String>,
}

/// One subtitle a finder placed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitlePlacement {
    /// The file beside the media it was placed in.
    pub file: String,
    /// Its language, as an ISO 639-1 code.
    pub language: String,
    /// The provider it came from.
    pub provider: String,
}

/// One provider a subtitle finder offers, and whether it is in use.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleProviderRead {
    /// Whether it needs an account.
    pub account: bool,
    /// Whether the finder uses it.
    pub in_use: bool,
    /// Its name, as the finder names it.
    pub name: String,
    /// Whether it needs a paid tier.
    pub paid: bool,
    /// Where it stands.
    pub state: super::SubtitleProviderState,
}

/// Where a provider a subtitle finder offers stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SubtitleProviderState {
    /// It answers.
    #[serde(rename = "working")]
    Working,
    /// It turned the finder away for asking too often.
    #[serde(rename = "rate-limited")]
    RateLimited(Box<super::SubtitleProviderStateRateLimited>),
    /// It cannot be reached.
    #[serde(rename = "unavailable")]
    Unavailable(Box<super::SubtitleProviderStateUnavailable>),
    /// It does not take the credential the finder holds for it.
    #[serde(rename = "refused")]
    Refused(Box<super::SubtitleProviderStateRefused>),
    /// The finder does not use it.
    #[serde(rename = "off")]
    Off,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SubtitleProviderState, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SubtitleProviderState {
    const TAG: Option<&str> = None;
    const KNOWN: &[&str] = &["working", "rate-limited", "unavailable", "refused", "off"];
}

/// The `SubtitleProviderStateRateLimited` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleProviderStateRateLimited {
    /// When it may be asked again, in whole Unix seconds.
    pub until: i64,
}

/// The `SubtitleProviderStateRefused` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleProviderStateRefused {
    /// Why, in the finder's words.
    pub why: String,
}

/// The `SubtitleProviderStateUnavailable` shape.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleProviderStateUnavailable {
    /// Why, in the finder's words.
    pub why: String,
}

/// One title a curator files, named by the kind it files it as and the curator's own id
/// for it, and from minor 2 one episode of it by its season and number.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitledItem {
    /// The one episode of it meant, from minor 2; none for the whole title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode: Option<super::EpisodeNumbers>,
    /// The curator's own id for it.
    pub id: i64,
    /// The kind of video it is filed as.
    pub which: super::MediaKind,
}

/// The subtitle finder, and what a subtitles command did with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SubtitlesReport {
    /// What each fetch asked for came to; empty where none was asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fetched: Option<Vec<super::ItemFetched>>,
    /// The finder, by the service id it runs under; absent where the stack has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finder: Option<String>,
    /// The household's language profile: each wanted language as an ISO 639-1 code, most
    /// wanted first; empty where it is unset.
    pub languages: Vec<String>,
    /// Each item the finder tracks that lacks a wanted language.
    pub missing: Vec<super::MissingSubtitles>,
    /// Whether the wiring is proved.
    pub proof: super::Proof,
    /// Each provider the finder offers.
    pub providers: Vec<super::SubtitleProviderRead>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    pub rehearsed: bool,
    /// Where the finder stands.
    pub state: super::SubtitlesState,
}

/// Where a subtitle finder stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SubtitlesState {
    /// No provider is in use, a curator is not watched, or the stack has no finder.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// No language profile is set, so nothing is sought.
    #[serde(rename = "no-profile")]
    NoProfile,
    /// No test fetch has placed a subtitle in a wanted language.
    #[serde(rename = "unproven")]
    Unproven,
    /// The test fetch placed a subtitle in a wanted language.
    #[serde(rename = "ready")]
    Ready,
    /// A fetch is running.
    #[serde(rename = "fetching")]
    Fetching,
    /// Proved, and no tracked item lacks a wanted language.
    #[serde(rename = "complete")]
    Complete,
    /// A provider in use is refused, rate-limited or unavailable.
    #[serde(rename = "degraded")]
    Degraded,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What a watch saw, once the data root it was guarding was lost.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SupervisionReport {
    /// The forms that were being watched, and are now stopped.
    pub forms: Vec<String>,
    /// Why the watch ended: the data root vanished, or a different volume took
    /// its place — or, on a run that only said what a watch would do, that nothing
    /// was watched at all.
    pub reason: String,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Whether stopping the services succeeded.
    pub stopped: bool,
    /// The watch this run would have kept, where it only said what it would do.
    ///
    /// A guard is the one command with no ending of its own, so a rehearsal of it
    /// cannot be the command with its last step left out — it would hold until the
    /// drive was pulled. What it answers with is this instead, and the fields above
    /// then describe a watch that never began: nothing ended, and nothing was
    /// stopped. Absent on every watch that actually ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub would: Option<super::Vigil>,
}
