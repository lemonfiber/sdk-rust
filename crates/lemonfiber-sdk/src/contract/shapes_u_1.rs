/// A part lemonfiber's record says it holds that a start could not check, left running:
/// its adapter could not be asked, did not answer, or did not say for certain who holds it
/// within the start's patience.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unchecked {
    /// The service speaking `owner.claim` in front of it, which was asked who holds it.
    pub adapter: String,
    /// The service left running.
    pub service: String,
    /// Why who holds it could not be checked.
    pub why: String,
}

/// A part a first start could not claim, stopped again unless `unstopped` names it still
/// running.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unclaimed {
    /// The service speaking `owner.claim` in front of it, which was asked to claim it; none
    /// where what is installed or what is held back could not be read to find it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    /// The service nobody it trusts holds.
    pub service: String,
    /// Why it is not lemonfiber's: open still, a claim that failed, an adapter that did not
    /// answer, or what would say so could not be read.
    pub why: String,
}

/// What a monitor was asked to watch, what it watches instead, and why.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unconfigured {
    /// What it was asked to watch.
    pub wanted: String,
    /// What it watches.
    pub watches: String,
    /// Why, in the stack's words.
    pub why: String,
}

/// A container running under this project that the stack description never declared.
///
/// Its own type rather than a [`Service`] with the fields left blank. A service
/// carries a profile and a criticality, and there is no honest value for either here:
/// filling them in would have lemonfiber asserting how much something matters when
/// the only thing it knows about it is that it exists.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Undeclared {
    /// What it does for the operator — which is exactly what is not known.
    pub describes: String,
    /// The Compose service name the engine reports it under.
    pub id: String,
    /// What it is doing, read the same way a declared service's state is.
    pub state: super::ServiceState,
}

/// A single reversal, for the surface to carry out.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Undo {
    /// What reversing it does.
    pub action: super::Action,
    /// The service or file to reverse it against.
    pub target: String,
}

/// What became of the files a curator was asked to delete.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "outcome")]
#[non_exhaustive]
pub enum UndoDeleted {
    /// None stands where they were.
    #[serde(rename = "gone")]
    Gone,
    /// Some still stand where they were.
    #[serde(rename = "kept")]
    Kept {
        /// How large they are together, in bytes.
        bytes: u64,
        /// How many.
        files: u64,
    },
    /// Whether they are gone could not be read.
    #[serde(rename = "unread")]
    Unread {
        /// Why not.
        why: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<UndoDeleted, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for UndoDeleted {
    const TAG: Option<&str> = Some("outcome");
    const KNOWN: &[&str] = &["gone", "kept", "unread"];
}

/// One title whose files putting a run back deletes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoDeleting {
    /// What became of them, once the curator was asked; left out before that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub became: Option<super::UndoDeleted>,
    /// How large they were together, in bytes, or null where that is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<u64>,
    /// How many files stood for it before, or null where that is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<u64>,
    /// The curator's reference for it.
    pub reference: String,
    /// The curator asked to delete them.
    pub target: String,
    /// What it is called.
    pub title: String,
    /// Why there is no number of files; left out where there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncounted: Option<String>,
    /// What the title is.
    pub unit: super::Unit,
}

/// One change a reversal did not put back, and why it did not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoLeft {
    /// Why it is still standing, in the operator's terms.
    pub because: String,
    /// What the change was against — a service, or lemonfiber's own environment file.
    pub target: String,
}

/// What putting one change back means beyond the change itself.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoNoted {
    /// What goes back, what does not go with it, and what to do instead.
    pub because: String,
    /// What the change was against.
    pub target: String,
}

/// What putting a run back came to.
///
/// A report rather than a bare list, because it is what an envelope carries and an
/// envelope carries a document. Two lists, and the second is the one that matters when
/// it is not empty: what went back, and what did not with the reason it did not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoReversal {
    /// Every title whose files a curator would be asked to delete, or was, with how many stood
    /// before and what became of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deletes: Option<Vec<super::UndoDeleting>>,
    /// Every grant to a third-party plugin putting these changes back ended, or would end;
    /// each says the plugin may still hold the credential.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Vec<super::CredentialGrantEnded>>,
    /// Every grant to a third-party plugin putting these changes back gave again, or would
    /// give again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub given: Option<Vec<super::CredentialGranted>>,
    /// What was not put back, each with the reason it was not.
    ///
    /// A reversal an operator asked for by name has to say what it did *not* do. Five
    /// changes asked back and three carried out is a machine in a state nobody has been
    /// told about, and "some of it worked" is the sentence that makes somebody go
    /// looking by hand. Empty where everything went back, which is the common case.
    ///
    /// On a run that only said what it would do, this is what it cannot promise: a
    /// change that goes back through the service that made it goes back only where that
    /// service is answering, and a rehearsal has not asked one.
    pub left: Vec<super::UndoLeft>,
    /// What putting these changes back means beyond the changes themselves.
    ///
    /// Empty on almost every run. What lands here is a change the judgement can put
    /// back in full and that still leaves something behind — the one in force today
    /// being a setting that re-points where data lives, which goes back while the
    /// library stays exactly where it was moved to.
    ///
    /// Neither list above can carry it. It did not fail to go back, so it is not what
    /// was left; and reporting only that it went back would send an operator looking
    /// for their files at an address that no longer names them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted: Option<Vec<super::UndoNoted>>,
    /// The name of what this rehearsal said would be deleted, to be carried back with the
    /// yes; left out where nothing would be, and where the run is no rehearsal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Whether this run only said what it would put back.
    ///
    /// A flag rather than a second shape, because the two lists mean the same thing
    /// either way and a caller reading them should read one document. What changes is
    /// the tense a surface says them in.
    pub rehearsed: bool,
    /// What was put back, in the order it was — or, on a run that only said what it
    /// would do, what would go back.
    pub reversed: Vec<super::Undo>,
    /// Each step that follows putting these changes back and did not come through.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Vec<super::Unsettled>>,
    /// What putting an update of a plugin back does with its versions and its data, where
    /// that is what was put back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<super::UndoneUpdate>,
    /// What is said of each monitor the outside watcher lost to it, its history with it, or
    /// would lose on a rehearsal, or why it kept one back. Absent where it lost none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watched: Option<String>,
}

/// What undoing an update of a plugin does with what one of its services keeps.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoneService {
    /// Whether the household's accounts go back with its data: each password, limit and
    /// account changed since the update.
    pub accounts: bool,
    /// The moment its data goes back to, just before the update. What it stored since is set
    /// aside, and comes back where the undo is undone. Null where its data stays as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goes_back_to: Option<super::Instant>,
    /// The service.
    pub service: String,
}

/// An update of a plugin that can be undone, or was: the versions it goes between, and what
/// becomes of the data of each service.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UndoneUpdate {
    /// The version it goes back from, with what it runs where `to` carries the same number.
    pub from: String,
    /// The plugin.
    pub plugin: String,
    /// Every service of the version it goes back to, in the order that version declares them.
    pub services: Vec<super::UndoneService>,
    /// The version it goes back to, with what it runs where `from` carries the same number.
    pub to: String,
}

/// A capability something asks for and nothing fills, and what asked for it.
///
/// The pair rather than the name: a capability nothing fills is a fact about the
/// stack, and a capability *`seerr` asks for* and nothing fills is a thing somebody
/// can act on. Reporting the first and leaving the second to be worked out is the
/// obscure failure at the point of use this exists instead of.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unfilled {
    /// The service that asked.
    pub by: String,
    /// What it asked for.
    pub capability: String,
    /// The medium it asked a filler of, where nothing filling it files that medium.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<String>,
    /// The media it asked a filler of, where nothing filling it files one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_types: Option<Vec<String>>,
    /// The upstream's own API it asked in, or every API it asked in any of, where no
    /// upstream filling it declares one of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<super::Apis>,
}

/// One download a teardown would interrupt.
///
/// Carries the protocol as well as the name, because "still downloading" is only
/// half of what an operator needs — the other half is which client to go and look in,
/// and a stack running both has two places it could be.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unfinished {
    /// What it is, as the client names it.
    pub name: String,
    /// How far along, from zero to a hundred.
    pub progress: u8,
    /// Which client has it.
    pub protocol: super::DashboardProtocol,
}

/// A wanted language a fetch found no subtitle in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnfoundSubtitle {
    /// The language, as an ISO 639-1 code.
    pub language: String,
    /// Why none was placed, in the finder's words.
    pub why: String,
}

/// A service a watch does not guard that still mounts the data location that was lost, so
/// what it writes there lands where the drive was.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unguarded {
    /// The command that stops it.
    pub command: Vec<String>,
    /// The service.
    pub service: String,
}

/// A removal, before or after it happened.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Uninstall {
    /// What removing would come to, or what it came to.
    pub manifest: super::UninstallManifest,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Whether anything was removed on this run.
    pub removal: super::UninstallRemoval,
    /// Each run of a service on its schedule that went on after the services were stopped: it
    /// ends by itself, so it is nothing the removal could not take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub still_going: Option<Vec<super::StillGoing>>,
}

/// The directory the backups lie in, which a removal leaves with everything in it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UninstallBackups {
    /// Whether they were all that was left of what lemonfiber keeps on this machine when
    /// this was read.
    pub alone: bool,
    /// How many archives it holds.
    pub archives: u64,
    /// Where it is.
    pub at: String,
    /// How to remove the directory for good, by hand.
    pub by_hand: String,
    /// What everything in it occupies.
    pub bytes: u64,
    /// Each archive a new install leaves when it prunes its own, by name.
    pub marked: Vec<super::UninstallMarked>,
    /// The archive made last, where there is one: what a new install is given back from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest: Option<String>,
    /// When that one was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest_made: Option<super::Instant>,
}

/// How much of a manifest was read and how much stood in for what could not be.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UninstallConfidence {
    /// Whether every source this tier needed answered.
    pub complete: bool,
    /// What could not be read, each in the words of whatever refused.
    ///
    /// The point of the field: a manifest that is short says so and says why, rather
    /// than reading as a machine with less on it than it has.
    pub unread: Vec<String>,
}

/// Something a removal could not take.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UninstallLeft {
    /// How to finish it by hand.
    pub by_hand: String,
    /// What is still there.
    pub name: String,
    /// What the machine said about it, verbatim.
    pub why: String,
}

/// What removing would come to, shown before anything is removed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UninstallManifest {
    /// What this reading names itself, so an answer says which reading it answered.
    pub agreement: String,
    /// Whether a backup was offered before configuration is destroyed, and how.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
    /// The backups that stay on this machine, where this removal would otherwise take the
    /// directory they lie in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backups: Option<super::UninstallBackups>,
    /// What the lines that are going occupy, where that is knowable.
    pub bytes: u64,
    /// What is still coming down, which stopping would interrupt.
    pub coming: Vec<super::Coming>,
    /// Each download client that did not say what it is downloading, which stopping may
    /// interrupt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coming_unread: Option<Vec<super::Unread>>,
    /// How much of this was read, and what could not be.
    pub confidence: super::UninstallConfidence,
    /// What is beneath the data location that the stack did not put there.
    ///
    /// Not a warning. While this is non-empty the data location is never removed as
    /// one tree, and only the stack's own directories beneath it are offered.
    pub foreign: Vec<super::Foreign>,
    /// Every line it reaches, each said to be going or said to be kept.
    pub items: Vec<super::Item>,
    /// What it leaves alone, in the operator's words.
    pub keeps: String,
    /// What lemonfiber cannot remove, each with how to remove it by hand.
    pub outside: Vec<super::Outside>,
    /// What it takes, in the operator's words.
    pub removes: String,
    /// Which removal this is.
    pub tier: super::Tier,
    /// Whether the data location is on a network share or a drive that unplugs.
    ///
    /// Said where it is, so removing across a mount an operator forgot was a mount is
    /// something they read before agreeing rather than after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
}

/// An archive a new install leaves when it prunes its own.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UninstallMarked {
    /// When it was made.
    pub made: super::Instant,
    /// What it is called.
    pub name: String,
}

/// Whether anything was removed on this run, and what became of it.
///
/// Four states rather than the five a removal passes through. `removing` is the
/// interval between the last two and is said through the narrator as it happens — a
/// value returned at the end cannot be the state a run is in while it runs, and a
/// variant nothing could ever answer with would be a state that is documentation
/// pretending to be a value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum UninstallRemoval {
    /// Everything is enumerated with its size, and nothing has been removed.
    #[serde(rename = "surveyed")]
    Surveyed,
    /// The tier and the manifest were agreed to, and this run changes nothing — the
    /// state a rehearsal ends in.
    #[serde(rename = "confirmed")]
    Confirmed,
    /// Everything the manifest named as going is gone.
    #[serde(rename = "complete")]
    Complete {
        /// The backups left on this machine, the one just made among them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        backups: Option<super::UninstallBackups>,
        /// The credentials this destroyed, said rather than left to be inferred.
        credentials: Vec<String>,
        /// What went, by the name the manifest gave it.
        gone: Vec<String>,
        /// Whether no backup was made of the configuration this destroyed, because no file
        /// of it was there to copy.
        not_backed_up: bool,
    },
    /// Some of it could not be removed, and each of those is named with how to
    /// finish it by hand.
    #[serde(rename = "partial")]
    Partial {
        /// The backups left on this machine, the one just made among them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        backups: Option<super::UninstallBackups>,
        /// The credentials this destroyed.
        credentials: Vec<String>,
        /// What went, by the name the manifest gave it.
        gone: Vec<String>,
        /// What is still there, and how to remove it.
        left: Vec<super::UninstallLeft>,
        /// Whether no backup was made of the configuration this destroyed, because no file
        /// of it was there to copy.
        not_backed_up: bool,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<UninstallRemoval, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for UninstallRemoval {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["surveyed", "confirmed", "complete", "partial"];
}

/// What one ask is for, within its medium.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "medium")]
#[non_exhaustive]
pub enum Unit {
    /// An album or a whole artist.
    #[serde(rename = "music")]
    Music {
        /// The `unit` field.
        unit: Box<super::MusicUnit>,
    },
    /// A book, a whole author or a series.
    #[serde(rename = "books")]
    Books {
        /// The `unit` field.
        unit: Box<super::BookUnit>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Unit, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Unit {
    const TAG: Option<&str> = Some("medium");
    const KNOWN: &[&str] = &["music", "books"];
}

/// One area the operator declared unmanaged, as it covers things now.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnmanagedReport {
    /// The area as written, a control or layout character written as its bytes in hex.
    pub area: String,
    /// Whether `area` was cut short.
    pub area_cut: bool,
    /// Each thing the area covers now, in the order the stack holds them. Empty where it
    /// covers nothing.
    pub covers: Vec<super::CoveredReport>,
    /// How many covered things `covers` leaves out for being too many.
    pub covers_more: u64,
    /// The reason the operator gave, written as `area` is.
    pub why: String,
    /// Whether `why` was cut short.
    pub why_cut: bool,
}

/// What is to happen to content the media server has no rating for.
///
/// A choice rather than a default, because a great deal of content carries no rating
/// and either answer is wrong for somebody: holding it back makes legitimate content
/// invisible, and letting it through lets through the one thing nobody vetted.
///
/// Spelled `HeldBack` and `LetThrough` rather than blocked and allowed, because
/// [`Allowed`] is the shape this sits on and a field called `unrated: Allowed` would
/// read as the opposite of what it is.
///
/// A word rather than a flag on both the read and the write, so the setting is named
/// the same in the answer that reports it as in the call that made it — and so neither
/// [`Access`] nor the report built from it becomes a row of four unlabelled booleans.
///
/// Letting it through is the default because it is the media server's: a new account
/// is made holding nothing back, so that is the state an account is found in rather
/// than a decision anybody took.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Unrated {
    /// Content with no rating is held back.
    #[serde(rename = "held-back")]
    HeldBack,
    /// Content with no rating is let through.
    #[serde(rename = "let-through")]
    LetThrough,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A curator or download client a pass could not reach or verify.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unreached {
    /// The service, by its id.
    pub service: String,
    /// Why, in words.
    pub why: String,
}

/// A download client a stop would stop that did not say what it is downloading.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unread {
    /// Why it did not say.
    pub because: super::UnreadBecause,
    /// The kind of client it is.
    pub protocol: super::DashboardProtocol,
    /// The client, by the service it runs as.
    pub service: String,
}

/// Why a download client did not say what it is downloading.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum UnreadBecause {
    /// It was asked and did not answer.
    #[serde(rename = "silent")]
    Silent,
    /// It answered, and what it answered does not say what it is downloading.
    #[serde(rename = "refused")]
    Refused,
    /// Nothing here can ask it.
    #[serde(rename = "unasked")]
    Unasked,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// An action this machine is not set up for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unready {
    /// Which it is.
    pub action: super::Unserved,
    /// Why, as the operator is told it.
    pub said: String,
}

/// An action a surface offers only where the machine is set up for it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Unserved {
    /// Playing a title in a browser.
    #[serde(rename = "play")]
    Play,
    /// Inviting somebody.
    #[serde(rename = "invite")]
    Invite,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A step that follows an act and did not come through, while the act itself held.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unsettled {
    /// What to do about it.
    pub remedy: super::Remedy,
    /// The step, by what it holds in step with the act.
    pub step: String,
    /// Why it did not come through.
    pub why: String,
}

/// A service an act started that a proof owed it did not hold for, left running because it
/// could not be stopped again.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unstopped {
    /// Why it could not be stopped.
    pub because: String,
    /// The service.
    pub service: String,
}

/// Something lemonfiber cannot act on, named rather than passed over.
///
/// Written for a migration survey and read by two reports now. The second is the
/// status of a stack the operator maintains themselves, where a service declaring an
/// API this build cannot reach is named the same way — what, and why — rather than
/// being dropped from every feature that would have used it. One shape for both,
/// because "named rather than passed over" is the whole of what either is saying and
/// two shapes would be two ways of saying it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UnsupportedReport {
    /// Why lemonfiber cannot act on it, in the operator's terms.
    pub because: String,
    /// What was found, by the name the thing that found it gives it — a project and
    /// service for a survey, a service id for a stack lemonfiber runs.
    pub what: String,
}

/// How many live streams whose passes lapsed unrenewed were closed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Untuned {
    /// How many were closed.
    pub closed: u64,
}

/// The operator's own overlay, named because nothing in it was held to the model.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Unvetted {
    /// Where the overlay is.
    pub overlay: String,
    /// Every service it changes, by the names it gives them.
    pub services: Vec<String>,
}

/// An install of a part the bundle installs that a start offers, by the plugin and the
/// offer its install reads as.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpInstallOffered {
    /// Every approval its install's reading lists, each given apart from the offer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approvals: Option<Vec<String>>,
    /// The name its install's offer goes by, where it could be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin the bundle installs, in place of the stack's own service of its id.
    pub plugin: String,
    /// Every service its install has take a privileged shape, with what the shape gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taking: Option<Vec<super::PluginTaking>>,
    /// Why its install could not be read, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What one service's update came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpdateApplied {
    /// What went wrong, where anything did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// How it ended.
    pub ending: super::Ending,
    /// The version it was standing on before the run.
    pub from: String,
    /// How it could be put back, given how it ended.
    pub reversal: super::UpdateReversal,
    /// The service it is about.
    pub service: String,
    /// The version the run was moving it to.
    pub to: String,
}

/// What updating one service would change.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpdateChange {
    /// What the step means, in the words an operator decides on.
    pub because: String,
    /// The version it is standing on now.
    pub current: String,
    /// Whether taking it is a step nothing walks back.
    pub irreversible: bool,
    /// How large the step between them is.
    pub jump: super::Jump,
    /// Whether lemonfiber refuses to take it at all.
    pub refused: bool,
    /// The service, by its manifest id, which is also its Compose service name.
    pub service: String,
    /// The version this build pins for it.
    pub target: String,
}

/// Where this copy of lemonfiber stands, and what moving it would come to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpdateReport {
    /// What updating leaves alone, and what it needs afterwards.
    pub afterwards: String,
    /// The version the operator asked to move to, where they asked for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<String>,
    /// Where the running binary is, with any link followed, or nothing where this
    /// machine would not say.
    ///
    /// The answer to which of several copies on a search path is the one that ran, so
    /// a version somebody quotes can be attributed to a file rather than to a name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// What a release brings besides the program, and when any of it is fetched.
    pub carries: String,
    /// What the version on offer says it changed, as its release page words it.
    ///
    /// The question an operator is actually weighing. Carried as the notes were
    /// written rather than taken apart here, because what a surface does with them
    /// is a surface's business — a terminal flattens them, a browser renders them,
    /// and a script wants them as they came.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<String>,
    /// Exactly what to type, where there is something exact to type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Whether the version named can read the configuration on this machine.
    ///
    /// Only where a version was named, since it is the question a downgrade asks and
    /// nothing else does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configuration: Option<String>,
    /// How this copy got onto the machine.
    pub installed: super::Installed,
    /// Why there is nothing exact to type, where there is not; or, where typing the
    /// command is not the whole of the move, what has to follow it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
    /// The newest version released, where the check could read one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offered: Option<String>,
    /// The tool that owns this copy, where one does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Whether the directory holding the running binary can be written to.
    ///
    /// Nothing where it was not asked, which is every copy a package manager owns —
    /// replacing one of those is that tool's business and not this one's. Asked by
    /// trying rather than by reading permission bits, and reported rather than acted
    /// on: a copy this operator cannot replace is a thing to say with the path, never
    /// a reason to go looking for a way to become somebody else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaceable: Option<bool>,
    /// The version running now.
    pub running: String,
    /// Which of the states this is.
    pub standing: super::SelfUpdateStanding,
    /// Why availability could not be told, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub untold: Option<String>,
}

/// How a service could be put back the way it was.
///
/// The distinction is the whole of why this is reported rather than left to be
/// worked out: pinning the previous image again is a minute's work, and restoring a
/// backup is an evening. Offering the first where only the second can succeed is
/// worse than offering nothing, because it is acted on.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum UpdateReversal {
    /// Nothing opened its state on the newer image, so the previous one runs again
    /// exactly as it did.
    #[serde(rename = "rollback")]
    Rollback,
    /// The newer image was started, so its state may already have been migrated and
    /// the backup is the only way back.
    #[serde(rename = "restore")]
    Restore,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where the stack stands against the versions this build pins.
///
/// Exactly one of these is true of a run at a time. A surface that had to say
/// "updates available, and also partly applied" would be reporting the question
/// rather than the answer.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum UpdateState {
    /// Every service is standing on the version pinned for it, and no plugin has an update
    /// or a move on offer.
    #[serde(rename = "current")]
    Current,
    /// Newer versions are pinned than what is running, of a service or a plugin, and
    /// nothing has been applied.
    #[serde(rename = "updates-available")]
    UpdatesAvailable,
    /// Everything that had an update took it.
    #[serde(rename = "updated")]
    Updated,
    /// Some were updated and one was not; a service that was not stopped the run there.
    #[serde(rename = "partial")]
    Partial,
    /// Nothing was updated of what was asked for.
    #[serde(rename = "failed")]
    Failed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One media type an upgrade covers: its chosen quality, that quality's cost, and —
/// once confirmed — what became of asking its service to re-search.
///
/// Reported per media type rather than as one figure, because each type carries its
/// own preset and so its own cost: film at maximum and television at space-saving are
/// upgraded to different bars, and a single number would misstate one of them.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpgradeMedia {
    /// The media type: `tv`, `movies` or `music`.
    pub media_type: String,
    /// What became of the re-search, or `None` where the upgrade was not confirmed
    /// and only the cost was stated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<super::Triggered>,
    /// The preset in force for it, or for music the format.
    pub preset: String,
    /// What upgrading it costs in total: the runtime its curator holds below the cutoff
    /// times the bytes an hour takes at that preset or format.
    pub total: super::Total,
}

/// What upgrading existing content did, or — unconfirmed — would do.
///
/// Upgrading re-acquires the existing library at the chosen quality, which is a
/// large, bandwidth-expensive operation, so it is a separate explicit action whose
/// cost is stated before it runs and which does nothing until confirmed. Each curator
/// re-searches against its own current cutoff, so the report speaks per media type
/// rather than asserting one preset across the library.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpgradeReport {
    /// Whether the operator confirmed; without it nothing was triggered, only the
    /// cost stated.
    pub confirmed: bool,
    /// Per media type: its preset, that preset's cost, and — confirmed — the outcome.
    pub media: Vec<super::UpgradeMedia>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
}
