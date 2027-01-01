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
    /// What this listing names itself, where a removal was asked for and the container engine did
    /// not say whether a service still runs: given back as `unseen`, exactly this goes all the
    /// same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreement: Option<String>,
    /// That a removal makes no backup, and how to keep what it takes.
    pub backup: String,
    /// What is on this machine that is not lemonfiber's to keep or remove.
    pub beside: Vec<super::StoredBeside>,
    /// Each job this machine keeps running for lemonfiber, which a removal takes off it but
    /// for another installation's. Nothing where they could not be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub jobs: Option<Vec<super::StoredJob>>,
    /// Each thing kept, configuration first and then what can be made again.
    pub kept: Vec<super::Kept>,
    /// The backups, where they are all that is left of what lemonfiber keeps here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only_backups: Option<super::UninstallBackups>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Whether this run removed any of it.
    pub removal: super::StoredRemoval,
    /// The two directories all of it lives under.
    pub roots: Vec<super::Root>,
    /// Each service still running, by its id, which a removal is refused for. Nothing where
    /// the container engine did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<Vec<String>>,
    /// Each service whose own files lie in those directories, and so go with them.
    pub services: Vec<super::StoredService>,
}

/// Something on this machine that lemonfiber neither keeps nor removes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoredBeside {
    /// What it is.
    pub what: String,
    /// Whose it is, and why it is not lemonfiber's to take away.
    pub why: String,
}

/// A job this machine keeps running for lemonfiber.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoredJob {
    /// Why a removal leaves it, where it is another installation's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kept: Option<String>,
    /// The name it is installed under.
    pub name: String,
    /// What it does.
    pub what: String,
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

/// A service's own files among what is kept: what it wrote itself, which nothing can make
/// again.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StoredService {
    /// Each directory of its own there is.
    pub at: Vec<String>,
    /// The service, by its id.
    pub service: String,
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
    /// Each capability `now` fills from then on as well, in the same act.
    pub along: Vec<super::Along>,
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
    /// What people call the parts the change starts again, each once whatever it is made of.
    pub starts_called: Vec<String>,
    /// Each part the change takes out of its form, stopped with its configuration and
    /// data kept where they are.
    pub stops: Vec<String>,
    /// What people call the parts the change stops, each once whatever it is made of.
    pub stops_called: Vec<String>,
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
    /// Each stopped part the change starts whose container is created again first, because a
    /// network of the project it was on is gone or was made anew, or on a reading would be:
    /// what it keeps in its volumes stays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_again: Option<Vec<super::CreatedAgain>>,
    /// Every grant to a third-party plugin of the credential of a service the change passes
    /// over, ended by it or on a reading that it would end; each says the plugin may still
    /// hold the credential.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Vec<super::CredentialGrantEnded>>,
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
    /// Each other running service the change stops and starts again, or on a reading would: one
    /// whose entry or network it moves, and one inside the network of such a service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restarts: Option<Vec<String>>,
    /// What the choice means for inviting and for who signs in now, where the household
    /// would watch from a media server that holds none of the accounts lemonfiber makes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signing_in: Option<String>,
    /// The change itself, and what it would leave with nothing filling it.
    pub substitution: super::Substitution,
    /// Each part the change was to stop or start and could not, and each service it
    /// brought up that did not become healthy or answer, with why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unran: Option<Vec<super::SubstitutionUnran>>,
    /// Each step after the act that did not come through, with why and what to do about it. The
    /// act held and is not undone for it. Absent where every such step came through, where the
    /// act owed none, and on a rehearsal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Vec<super::Unsettled>>,
    /// The operator's overlay and every service it changes, where there is one: merged
    /// over the project this choice would write, and held to nothing lemonfiber vets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unvetted: Option<super::Unvetted>,
    /// What is said of each monitor the outside watcher lost to the act, its history with it,
    /// or would lose on a reading, or why it kept one back. Absent where it lost none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watched: Option<String>,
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
    /// When it may be asked again.
    pub until: super::Instant,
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
    /// The curator's own id for it, as text from minor 3.
    pub id: super::SubtitledItemId,
    /// The kind of video it is filed as.
    pub which: super::MediaKind,
}

/// The curator's own id for it, as text from minor 3.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SubtitledItemId {
    /// The `Text` variant.
    Text(String),
    /// The `Integer` variant.
    Integer(i64),
    /// A value this client was not generated with, as it arrived.
    Unrecognised(serde_json::Value),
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
    /// Each service outside the forms that still mounts the lost data location, left running.
    pub outside: Vec<super::Unguarded>,
    /// Why the watch ended: the data root vanished, or a different volume took
    /// its place — or, on a run that only said what a watch would do, that nothing
    /// was watched at all.
    pub reason: String,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Each service that ran and that the watch stopped.
    pub services: Vec<String>,
    /// Whether stopping the services succeeded.
    pub stopped: bool,
    /// Each service the watch could not stop, with why.
    pub unstopped: Vec<super::Unstopped>,
    /// The watch this run would have kept, where it only said what it would do.
    ///
    /// A guard has no ending of its own, so a rehearsal of it cannot be the command with
    /// its last step left out — it would hold until the drive was pulled. What it answers
    /// with is this instead, and the fields above then describe a watch that never began:
    /// nothing ended, and nothing was stopped. Absent on every watch that actually ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub would: Option<super::Vigil>,
}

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
