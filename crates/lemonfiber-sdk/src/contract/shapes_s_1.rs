/// The setting naming when a run-and-exit service runs, and the times where it holds
/// nothing.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Schedule {
    /// The times where the setting holds nothing: a five-field cron expression or one of
    /// `@hourly`, `@daily`, `@weekly` and `@monthly`.
    pub default: String,
    /// The setting, as `<namespace>:<name>`: a plugin's id, or a stack service's own id.
    pub setting: String,
}

/// One run of a run-and-exit service, as it ended.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScheduledRun {
    /// When it ended.
    pub ended: super::Instant,
    /// How it exited, absent where it never started or a signal ended it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<i32>,
    /// The last lines it wrote, oldest first, each with any credential in it withheld;
    /// none to a key, a member or the shared stream, none of which is handed them.
    pub log: Vec<String>,
    /// When it started.
    pub started: super::Instant,
}

/// One run-and-exit service, as its runs left it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScheduledService {
    /// Whether this machine's scheduler holds its job, so its times are fired.
    pub fired: bool,
    /// Its health: how its last run exited.
    pub health: super::RunHealth,
    /// Its id, which is its Compose service name.
    pub id: String,
    /// Its last run, where it has run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<super::ScheduledRun>,
    /// What it is called in front of an operator.
    pub name: String,
    /// Whether a run of it is going now.
    pub running: bool,
    /// How many of its times fell due while a run was still going, each skipped.
    pub skipped: u32,
}

/// How much of the stack a backup covers.
///
/// Whole-stack is the common case, but restoring one service is often what is
/// actually wanted — one curator's configuration mangled while the rest is fine —
/// so the scope is recorded in the archive and honoured on the way back.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "scope")]
#[non_exhaustive]
pub enum Scope {
    /// Every service's configuration, plus lemonfiber's own and the stack.
    #[serde(rename = "whole_stack")]
    WholeStack,
    /// One named service's configuration alone.
    #[serde(rename = "service")]
    Service {
        /// The service whose configuration this covers.
        name: String,
    },
    /// An existing setup's own configuration, at the host paths it keeps it in.
    ///
    /// The one scope whose sources are not lemonfiber's layout. A capture taken
    /// before a takeover has to cover the tree that is already there — lemonfiber's
    /// own holds nothing worth protecting until the takeover has happened — so the
    /// host path each tree was read from is recorded here, in the manifest, rather
    /// than inferred from a layout that does not describe it.
    ///
    /// Recording those paths is also what makes putting one back an ordinary
    /// extraction the operator performs deliberately, rather than something
    /// lemonfiber does on their behalf into a tree it does not manage.
    #[serde(rename = "existing")]
    Existing {
        /// The Compose project the capture was taken from.
        project: String,
        /// The host trees captured, in the order the survey reported them.
        trees: Vec<super::Tree>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Scope, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Scope {
    const TAG: Option<&str> = Some("scope");
    const KNOWN: &[&str] = &["whole_stack", "service", "existing"];
}

/// One score a diff changes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScoreChange {
    /// The custom format, by name.
    pub format: String,
    /// What the curator gives it now; absent where it gives it nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<i32>,
    /// The quality profile, by name.
    pub profile: String,
    /// What the catalogue gives it.
    pub to: i32,
}

/// A release's score explained from the curator's own answers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ScoreExplained {
    /// The curator that scored it; absent where none files that media type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curator: Option<String>,
    /// The profile's cutoff score; absent where no profile scores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cutoff: Option<i32>,
    /// Each custom format it matches.
    pub formats: Vec<super::FormatContribution>,
    /// What it was asked of.
    pub media_type: String,
    /// The profile's minimum score; absent where no profile scores it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum: Option<i32>,
    /// The quality profile that scores it, by name; absent where none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// The release, by its title.
    pub release: String,
    /// How the total stands against them.
    pub standing: super::ScoreStanding,
    /// What they come to.
    pub total: i32,
    /// Why it could not be explained, in the operator's words; absent where it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// How a release's total stands against the profile it answers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ScoreStanding {
    /// Below the profile's minimum: the curator does not take it.
    #[serde(rename = "below-minimum")]
    BelowMinimum,
    /// At or past the minimum and short of the cutoff: taken, and upgraded past.
    #[serde(rename = "taken")]
    Taken,
    /// At or past the cutoff: taken, and nothing upgrades it.
    #[serde(rename = "at-cutoff")]
    AtCutoff,
    /// The curator parses it as nothing it holds, so no profile scores it.
    #[serde(rename = "unprofiled")]
    Unprofiled,
    /// The curator could not be asked.
    #[serde(rename = "unknown")]
    Unknown,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What a search that could tell this trace's stall apart would spend, and what it covers.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Searchable {
    /// What the search covers: the curator's wanted list at the quality in force.
    pub covers: String,
    /// What the search spends, in the stack's words.
    pub spends: String,
}

/// What asking a cross-seed pass came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum Searched {
    /// A pass started.
    #[serde(rename = "started")]
    Started,
    /// A pass was already running, so none started.
    #[serde(rename = "busy")]
    Busy,
    /// The tool did not start one.
    #[serde(rename = "unanswered")]
    Unanswered {
        /// Why, in the tool's words.
        why: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<Searched, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Searched {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["started", "busy", "unanswered"];
}

/// One season of a series, with its episodes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Season {
    /// Its episodes, in order, each with where it is served.
    pub episodes: Vec<super::Episode>,
    /// What the server tells it apart by.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// Its number in the series, where it has one. Specials often have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
}

/// How much of one season is actually here, and what is outstanding — the season-level
/// answer, which for a series is the one an operator can act on.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SeasonCoverage {
    /// How many of the wanted parts are here.
    pub have: u64,
    /// The wanted parts that are not here yet, each carrying the stage it rests at, so
    /// one that stalled is told apart from one still downloading.
    pub outstanding: Vec<super::Part>,
    /// The season number. Season zero is where a service files specials.
    pub season: u32,
    /// How many parts nobody asked for — unmonitored and not on disk.
    pub unmonitored: u64,
    /// How many parts were asked for, or are already here — the denominator. Parts
    /// nobody asked for are counted separately rather than inflating this, so a season
    /// with every wanted episode present reads as complete even where specials are not.
    pub wanted: u64,
}

/// A key's secret, as it is handed over once.
///
/// It has no `Debug` that prints it and no way back from its digest, and nothing here
/// writes it anywhere: the one reply that carries it is the only place it appears.
pub type Secret = String;

/// A secret the operator entered for a service waiting for it, never with its value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SecretEntered {
    /// Each claim the first start of a service it starts asked, as a seed reports one: a
    /// part somebody else holds reads as refused and was left running. On a rehearsal, each
    /// claim it would ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Vec<super::Wiring>>,
    /// Every service held back that it releases while no running form holds it, which the
    /// next start of a form holding it starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred: Option<Vec<String>>,
    /// Whether a value is held now: false only on a rehearsal, which keeps nothing.
    pub held: bool,
    /// Each proof owed a service it starts, with what asking it came to.
    pub proved: Vec<super::PluginProving>,
    /// Every running service that reads it, restarted to read it.
    pub restarts: Vec<String>,
    /// The secret, as the settings read names it.
    pub secret: String,
    /// Every service held back that it starts, having given the last thing it waited for.
    pub starts: Vec<String>,
    /// Every service it started that was stopped again because a proof owed it did not
    /// hold.
    pub stopped: Vec<String>,
    /// Why the proofs owed the services it started could not be asked, or what they came to
    /// could not be kept, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unasked: Option<String>,
    /// Each part lemonfiber's record says it holds that its start left running, since who
    /// holds it could not be checked, with the adapter asked and why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unchecked: Option<Vec<super::Unchecked>>,
    /// Why the services it restarts or starts were not, or could not be on a reading that
    /// writes nothing, where that is so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestarted: Option<String>,
    /// Every service it started that a proof owed it did not hold for and that could not
    /// be stopped again, each with why.
    pub unstopped: Vec<super::Unstopped>,
    /// Whose it is.
    pub whose: super::Owner,
}

/// Where a secret's value came from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SecretFrom {
    /// The operator entered it.
    #[serde(rename = "operator")]
    Operator,
    /// A recipe captured it.
    #[serde(rename = "recipe")]
    Recipe,
    /// It is another service's credential, granted to cross.
    #[serde(rename = "granted")]
    Granted,
    /// lemonfiber made it at install.
    #[serde(rename = "minted")]
    Minted,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One secret, without its value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SecretRead {
    /// Where its value came from, where one is held or granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<super::SecretFrom>,
    /// Whether a value is held.
    pub held: bool,
    /// Its name.
    pub name: String,
    /// Each service that reads it.
    pub readers: Vec<super::Reader>,
    /// Whose it is.
    pub whose: super::Owner,
}

/// What a seed pass amounted to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SeedReport {
    /// Whether drift could be assessed, or the expected-state record was lost.
    pub assessment: super::Assessment,
    /// Whether this pass only said what it would do.
    ///
    /// A flag rather than a second shape, because every connection above means the
    /// same thing either way: what the service holds is what it holds, and what
    /// lemonfiber would write is what it would write. What changes is that two of the
    /// states are reachable only here, and that the last line of the report is an
    /// instruction to run it for real rather than to run it again.
    pub rehearsed: bool,
    /// Each service a stop of a part the seed could not claim left running, with why;
    /// none where every such part was stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unstopped: Option<Vec<super::Unstopped>>,
    /// Every connection attempted, and how each turned out.
    pub wirings: Vec<super::Wiring>,
}

/// How serious a reported connection is.
///
/// Drift is normal and usually the operator's own harmless edit, so it is reported
/// as information rather than a failure. It escalates to a warning only when the
/// drift breaks the stack — a root folder pointing where nothing exists, a download
/// client that no longer answers — and a warning that cannot be acted on is noise,
/// so a warning always names both what broke and what to do about it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "severity")]
#[non_exhaustive]
pub enum SeedSeverity {
    /// Nothing is broken: the connection is settled, or its drift is the operator's
    /// own edit that still works.
    #[serde(rename = "informational")]
    Informational,
    /// The connection breaks the stack. Both the breakage and a remediation are
    /// named, because a warning the operator cannot act on is noise.
    #[serde(rename = "warning")]
    Warning {
        /// What is broken, in the operator's terms.
        breakage: String,
        /// What to do about it.
        remediation: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SeedSeverity, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SeedSeverity {
    const TAG: Option<&str> = Some("severity");
    const KNOWN: &[&str] = &["informational", "warning"];
}

/// How one connection turned out after a seed pass.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum SeedState {
    /// Written and read back.
    #[serde(rename = "wired")]
    Wired,
    /// Written, and in force once `service` started again, as the adapter that took it
    /// answered.
    #[serde(rename = "restarted")]
    Restarted {
        /// A service started with it that the one gate holds back, left as it was, and
        /// why; absent where none was left.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        left: Option<String>,
        /// The service started again.
        service: String,
    },
    /// Present and correct; nothing was done.
    #[serde(rename = "already-wired")]
    AlreadyWired,
    /// Present but operator-changed; preserved.
    #[serde(rename = "drifted")]
    Drifted,
    /// A hand edit to the configuration a preset is held through, left in place: a run
    /// holding the curators to their preset does not write over it, and only
    /// `lemonfiber quality reapply` puts the preset back.
    #[serde(rename = "kept")]
    Kept {
        /// The edited configuration, as its upstream's configuration directory names it.
        path: String,
    },
    /// Present and still lemonfiber's own value, but behind lemonfiber's intent —
    /// it should be brought up to date. Reported until an update path applies it,
    /// and never overwritten in the meantime.
    #[serde(rename = "stale")]
    Stale,
    /// Both the service's value and lemonfiber's intent moved away from the
    /// baseline. The conflict is presented — the value the operator set beside the
    /// one lemonfiber would write — and the value left as it is; lemonfiber does not
    /// resolve it on its own.
    ///
    /// Both values are shown in the report and serialized with it, so a
    /// secret-bearing field must not report a conflict through this variant: a
    /// conflict in a secret is to be reported without either value on show, and
    /// wants a masked shape of its own rather than this one.
    #[serde(rename = "conflicted")]
    Conflicted {
        /// The value lemonfiber would write in its place.
        ours: String,
        /// The value the service now holds, as the operator set it; `None` where
        /// they cleared it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        yours: Option<String>,
    },
    /// An operator's edit adopted as the accepted state, kept across seeds and
    /// restores. Settled: lemonfiber leaves it as it is.
    #[serde(rename = "adopted")]
    Adopted,
    /// A value the service already held that lemonfiber never wrote — the operator's
    /// own, pre-existing. Adopted as the baseline this run rather than reported as
    /// drift, so an existing setup is taken on instead of flagged wholesale. Its
    /// value is not shown, so a secret among the adopted is never put on display.
    #[serde(rename = "unmanaged")]
    Unmanaged,
    /// Not there, or not at what lemonfiber would have it be, and this run only said
    /// so.
    ///
    /// The one outcome a pass that writes nothing can reach where a pass that writes
    /// would have written. What a real run would leave the service holding sits beside
    /// what it holds now, because a report saying a connection would be made without
    /// saying what it would be made *to* is a count rather than an account — and a
    /// count is what an operator asking for a rehearsal already has.
    ///
    /// Both values are serialized, so a secret-bearing field must not report through
    /// this variant carrying one. It does not have to: `ours` is absent exactly where
    /// a real run would generate the value rather than read it, which is the only
    /// place a credential arises — the media server's admin account. A value minted to
    /// describe a rehearsal is a secret that exists because somebody asked a question, and
    /// it would then have to be kept or thrown away.
    ///
    /// `yours` is absent where the service holds nothing, and where this run could not
    /// ask without writing — reading the household's telling means signing in as the
    /// owner, and a session is state on somebody else's service.
    #[serde(rename = "would-wire")]
    WouldWire {
        /// What a real run would leave it holding, or `None` where that value would be
        /// generated rather than read.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        ours: Option<String>,
        /// What the service holds now, or `None` where it holds nothing or could not
        /// be asked.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        yours: Option<String>,
    },
    /// An operator's own value a real run would take on as the accepted state, and
    /// this one did not.
    ///
    /// Apart from [`Self::WouldWire`] because it is the other direction: nothing would
    /// be written to the service at all, and what would move is lemonfiber's record of
    /// what it expects. Its value is not shown, exactly as [`Self::Unmanaged`] does not
    /// show one, so a secret among the adopted is never put on display by a question.
    #[serde(rename = "would-adopt")]
    WouldAdopt,
    /// A download client lemonfiber created in a curator, taken back out of it because
    /// nothing here answers where it points any more.
    #[serde(rename = "taken-back")]
    TakenBack,
    /// A download client a real run would take back, and this one did not.
    #[serde(rename = "would-take-back")]
    WouldTakeBack,
    /// An area the operator declared unmanaged. Nothing was read from the service and
    /// nothing was written to it, and the reason they gave is carried so a report says
    /// whose decision it was.
    ///
    /// Apart from [`Self::Unmanaged`], which lemonfiber *infers* from a value it has
    /// no record of having written, and which it adopts as the baseline so that later
    /// runs recognise it. This one is a decision somebody wrote down, and it holds
    /// whether or not lemonfiber would have had anything to say — nothing is adopted,
    /// because adopting would be the first half of managing it again.
    #[serde(rename = "observed")]
    Observed {
        /// Why the operator said to leave it alone, in their own words.
        reason: String,
    },
    /// Something on this machine fills what a service asks for, and nothing lemonfiber
    /// does connects the two — the filler names no API of its own, or one lemonfiber pairs
    /// with nothing the asker speaks.
    ///
    /// Settled, because no run changes it: the stack, or what is installed, has to. Said
    /// rather than left out, because a filler nothing reaches and a filler lemonfiber
    /// forgot would otherwise read the same, and the operator who installed one to stand
    /// in for another is the one who needs to know which.
    #[serde(rename = "unmatched")]
    Unmatched {
        /// What fills it, what asked, and why nothing connects them.
        reason: String,
    },
    /// A third-party plugin's service asks for what another service fills, and the
    /// connection would carry that service's credential, which the operator has not
    /// granted the plugin: declined, or never asked of them because the filler came after
    /// the plugin's install or replaced the one its grant was given for.
    ///
    /// Settled, because no run changes it: the operator's grant does.
    #[serde(rename = "not-granted")]
    NotGranted {
        /// The setting the credential is held under, never its value.
        credential: String,
        /// The command that grants it.
        cure: String,
    },
    /// Left off by the service that would follow it.
    #[serde(rename = "left-off")]
    LeftOff {
        /// Why it stays off, as the service's adapter says it.
        reason: String,
    },
    /// Prerequisite unavailable; a later run will complete it.
    #[serde(rename = "skipped")]
    Skipped {
        /// Why it could not be attempted.
        reason: String,
    },
    /// Attempted and rejected, carrying the service's own words.
    #[serde(rename = "failed")]
    Failed {
        /// What the service said.
        detail: String,
    },
    /// Refused by lemonfiber's own policy, carrying the reason a re-run will not
    /// resolve — such as two curators pointed at one root folder. Nothing it names
    /// was written, whether it was refused before the write or the write itself
    /// found nothing to land in.
    #[serde(rename = "refused")]
    Refused {
        /// Why it was refused, in lemonfiber's own words.
        reason: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SeedState, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SeedState {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &[
        "wired",
        "restarted",
        "already-wired",
        "drifted",
        "kept",
        "stale",
        "conflicted",
        "adopted",
        "unmanaged",
        "would-wire",
        "would-adopt",
        "taken-back",
        "would-take-back",
        "observed",
        "unmatched",
        "not-granted",
        "left-off",
        "skipped",
        "failed",
        "refused",
    ];
}

/// Where one completed download stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "standing")]
#[non_exhaustive]
pub enum SeedingStanding {
    /// Nothing ever linked it into a library: it was never imported, and removing
    /// it loses nothing.
    #[serde(rename = "never_imported")]
    NeverImported,
    /// It was imported and is still seeding, so removing it has a consequence
    /// outside this machine.
    #[serde(rename = "seeding")]
    Seeding {
        /// What it has uploaded against what it downloaded, in hundredths, as the
        /// client reports it.
        ///
        /// A whole number rather than a fraction because every report this product
        /// makes is compared for equality somewhere, and a fraction cannot be —
        /// two figures a client would call the same would not be. The hundredth is
        /// finer than any decision made on a ratio.
        ratio: u32,
    },
    /// The operator asked for this one to be left alone.
    #[serde(rename = "left_alone")]
    LeftAlone,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SeedingStanding, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SeedingStanding {
    const TAG: Option<&str> = Some("standing");
    const KNOWN: &[&str] = &["never_imported", "seeding", "left_alone"];
}

/// Where a copy of lemonfiber stands, in the words the specification uses.
///
/// Nothing known is the default, and it is the right one: a report built before
/// anything has been read has not established that this copy is current, and a
/// default that said so would be a claim made by an empty value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SelfUpdateStanding {
    /// The version running is the newest known.
    #[serde(rename = "current")]
    Current,
    /// A newer version exists, and replacing this copy is lemonfiber's own to do.
    #[serde(rename = "update-available")]
    UpdateAvailable,
    /// A newer version exists and a package manager owns this copy, so the update
    /// is that tool's to make.
    #[serde(rename = "managed-externally")]
    ManagedExternally,
    /// Availability could not be determined, which is not a fault and stops nothing.
    #[serde(rename = "check-failed")]
    CheckFailed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What a run serving the surface presents, answers to and wrote down.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServedReport {
    /// The certificate it presents, as it describes itself, where the run is encrypted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certificate: Option<super::Described>,
    /// Whether it presents a certificate, rather than plain text.
    pub encrypted: bool,
    /// The name a request has to carry beyond this machine, where the run is encrypted on
    /// a network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named: Option<String>,
    /// Whether it is offered to the network, rather than to this machine alone.
    pub network: bool,
    /// The port it listens on.
    pub port: u16,
    /// Why where it is served could not be written down, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrecorded: Option<String>,
}

/// One service, as it stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Service {
    /// How much its absence costs, so a summary can weigh it.
    pub criticality: super::Criticality,
    /// The services it needs before it can work: the one whose network it runs inside.
    /// Carried so a failure can be attributed to the thing underneath it rather
    /// than counted as one more independent thing wrong.
    pub depends_on: Vec<String>,
    /// What it does for the operator, in the stack's own words.
    ///
    /// Carried on the service rather than looked up where it is shown, because this
    /// is the one struct every surface reads: a listing, the machine-readable reply,
    /// the web API and the terminal's panel all render this, and a description
    /// fetched separately by each of them would be four chances to render three.
    ///
    /// The stack's words rather than lemonfiber's, for the reason its absence cost is:
    /// a stack that adds a service should not need a lemonfiber release before it can
    /// say what that service is for.
    pub describes: String,
    /// How it exited, where it has exited.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<i32>,
    /// Every form it is running for, in the order the stack declares them.
    ///
    /// All of them rather than one, because a service two forms share is there for
    /// both, and stopping one of them leaves it running for the other. Empty where no
    /// form it belongs to is up: a service nobody's form holds is not missing from one.
    pub forms: Vec<String>,
    /// The service's identifier, which is also its Compose service name.
    pub id: String,
    /// What it is called in front of an operator.
    pub name: String,
    /// The profile that declared it.
    pub profile: String,
    /// What it is doing.
    pub state: super::ServiceState,
}

/// The certificate lemonfiber makes for a service before it first starts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceCertificate {
    /// Where the certificate is written, relative to the configuration directory.
    pub certificate: String,
    /// Where its private key is written, relative to the configuration directory.
    pub key: String,
    /// The host names it is made out to.
    pub names: Vec<String>,
}

/// The command the engine runs inside a service's container to say it is up, and how
/// long a failing run does not count against it once it starts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceChecked {
    /// The program inside its image, then each argument, each a literal.
    pub command: Vec<String>,
    /// How long, in seconds, a failing run does not count against it once it starts.
    pub start_s: u32,
}

/// A value written exactly as declared.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ServiceConstant {
    /// A string.
    Text(String),
    /// An integer.
    Integer(i64),
    /// A boolean.
    Boolean(bool),
    /// A value this client was not generated with, as it arrived.
    Unrecognised(serde_json::Value),
}

/// The hosts outside the machine a service reaches, and the only ones.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceEgress {
    /// The hosts it reaches whenever it runs.
    pub hosts: Vec<super::ServiceEgressHost>,
    /// Each set of hosts it reaches only while one setting or the Plex link's mode opens it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opens: Option<Vec<super::ServiceEgressOpens>>,
    /// The version of the service whose source the hosts were read from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<String>,
}

/// One host outside the machine, and where in the service's source it is reached.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceEgressHost {
    /// The host, a lowercase DNS name of at least two labels.
    pub host: String,
    /// Each `path:line` in the service's source where it is reached.
    pub read_from: Vec<String>,
}

/// Hosts reached only while one condition holds.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceEgressOpens {
    /// The hosts it opens.
    pub hosts: Vec<super::ServiceEgressHost>,
    /// The feature, in the terms the operator reads.
    pub name: String,
    /// The Plex link mode it is open in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plex_link: Option<String>,
    /// The settings of the plugin's own, open where every one is `on`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Vec<String>>,
}

/// The container fields an install record keeps for a service, beyond those every
/// record already holds.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceFields {
    /// The other services of its plugin whose mount trees keep the accounts that decide who
    /// holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accounts_in: Option<Vec<String>>,
    /// The arguments its image's own entrypoint is handed, in order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    /// The certificate lemonfiber makes for it, where it declares one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certificate: Option<super::ServiceCertificate>,
    /// The command the engine runs inside it to say it is up, where its health is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<super::ServiceChecked>,
    /// Whether its configuration directory is read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_ro: Option<bool>,
    /// The name its container knows itself by, where it declares one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_hostname: Option<String>,
    /// Whether its data mount is read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_ro: Option<bool>,
    /// The hosts outside the machine it reaches through the egress lemonfiber writes beside
    /// it, where it declares them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress: Option<super::ServiceEgress>,
    /// Its environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<std::collections::BTreeMap<String, super::ServiceValue>>,
    /// The other services of its plugin it shares the plugin's one network with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joins: Option<Vec<String>>,
    /// Its memory ceiling.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mem_limit_mib: Option<u32>,
    /// The exporter it is scraped through, where it declares one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metrics: Option<super::ServiceMetrics>,
    /// Its further mounts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mount: Option<Vec<super::ServiceMount>>,
    /// The network it runs inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub network: Option<super::ServiceNetwork>,
    /// Where inside its container the pictures its page shows are mounted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pictures: Option<String>,
    /// How tightly it is held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub posture: Option<super::ServicePosture>,
    /// Its further published ports.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish: Option<Vec<super::ServicePublish>>,
    /// The paths beneath its configuration directory it rebuilds when they are missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rebuilt: Option<Vec<String>>,
    /// The sibling it configures as its upstream's rehearsal instance, and where that
    /// sibling's configuration directory lands in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rehearsal: Option<super::ServiceRehearsal>,
    /// When it runs, where it runs to completion on a schedule rather than for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<super::Schedule>,
    /// Where the whole configuration directory of the service it fronts lands in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shares_config: Option<String>,
    /// Its scratch paths in memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tmpfs: Option<Vec<String>>,
    /// Who it runs as, where declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_mode: Option<super::ServiceUserModeWritten>,
    /// The other service of its plugin it runs only beside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<String>,
}

/// The two variables an image reads the operator's uid and gid from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceIdVariables {
    /// The variable it reads the operator's gid from.
    pub gid_env: String,
    /// The variable it reads the operator's uid from.
    pub uid_env: String,
}

/// The exporter a service is scraped through.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceMetrics {
    /// The path its exporter answers at, from `/`.
    pub path: String,
    /// The port its exporter answers on inside the stack.
    pub port: u16,
    /// Each series it is expected to emit.
    pub series: Vec<String>,
}

/// A further path mounted from the service's own mount tree.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceMount {
    /// The relative path inside the mount tree.
    pub from: String,
    /// Whether it is mounted read-only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ro: Option<bool>,
    /// The absolute path inside the container.
    pub to: String,
}
