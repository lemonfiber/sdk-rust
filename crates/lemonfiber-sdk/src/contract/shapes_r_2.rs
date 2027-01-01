/// Where a respite stands against the clock.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "standing")]
#[non_exhaustive]
pub enum RespiteStanding {
    /// None was asked for.
    #[serde(rename = "none")]
    None,
    /// In force, with this long left.
    #[serde(rename = "in-force")]
    InForce {
        /// The `seconds` field.
        seconds: u64,
    },
    /// It ran out, this long ago. Said once, then cleared.
    #[serde(rename = "expired")]
    Expired {
        /// The `seconds` field.
        seconds: u64,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<RespiteStanding, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for RespiteStanding {
    const TAG: Option<&str> = Some("standing");
    const KNOWN: &[&str] = &["none", "in-force", "expired"];
}

/// What a restore said: what it would overwrite, and whether it did.
///
/// The listing is present either way, and that is the point of the shape. It is not
/// a separate request a surface may or may not make — it is the half of a restore
/// that happens before anything is overwritten, so every answer carries it and an
/// answer that overwrote nothing is one whose `done` is absent.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Restoration {
    /// The data location the restored settings name, and whether it is there. Absent where
    /// the archive holds no settings or names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_location: Option<super::DataLocation>,
    /// What was put back, or nothing where nothing was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done: Option<super::RestoreReport>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// What the archive holds and what restoring it would come to, read before
    /// anything was touched.
    pub would: super::Preview,
}

/// What a restore did.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RestoreReport {
    /// The lemonfiber version the archive was written by.
    pub from_version: String,
    /// The data root that was re-pointed, where the restore accepted one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relocated: Option<super::Relocation>,
    /// What was restored.
    pub scope: super::Scope,
    /// What each plugin update that was cut off before a restore of everything kept, moved out
    /// of the way.
    pub set_aside: Vec<super::RestoreSetAside>,
}

/// What an update that was cut off kept, moved out of the way by a restore of everything.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RestoreSetAside {
    /// The directory it is in now, which nothing reads and nothing takes away.
    pub at: String,
    /// The plugin whose update it was.
    pub plugin: String,
}

/// Where the line stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Restraint {
    /// Nothing is configured.
    #[serde(rename = "unlimited")]
    Unlimited,
    /// Limits are in force, with no schedule to switch them.
    #[serde(rename = "limited")]
    Limited,
    /// Inside the household's active hours, so the limits apply.
    #[serde(rename = "scheduled-active")]
    ScheduledActive,
    /// Outside them, so the line is the stack's.
    #[serde(rename = "scheduled-quiet")]
    ScheduledQuiet,
    /// A temporary override is lifting the limits, and will expire.
    #[serde(rename = "overridden")]
    Overridden,
    /// The month is close enough to a declared cap to say so.
    #[serde(rename = "cap-warning")]
    CapWarning,
    /// The cap has been reached and the declared behaviour applies.
    #[serde(rename = "cap-exceeded")]
    CapExceeded,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What one member is held to, in the words a household would use.
///
/// The two restrictions are one decision and two services: the media server decides
/// what may be *watched* and the request service what may be *asked for*. Setting one
/// without the other is the hole this vocabulary exists to name — a child who cannot
/// watch something but can pull it into the library has parents who set a limit and got
/// half of one.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Restriction {
    /// Nothing is held back from them.
    #[serde(rename = "unrestricted")]
    Unrestricted,
    /// Held to a highest rating.
    #[serde(rename = "rating-limited")]
    RatingLimited,
    /// Held to some of the libraries.
    #[serde(rename = "library-limited")]
    LibraryLimited,
    /// Held to both a rating and some of the libraries.
    #[serde(rename = "both")]
    Both,
    /// What they may watch is limited and what they may ask for is not.
    #[serde(rename = "inconsistent")]
    Inconsistent,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One stored value, handed back because the operator asked for it and said so.
///
/// Separate from [`Held`] rather than a field on it, so that the inventory cannot
/// carry a value by accident: a surface that renders the inventory has nothing to
/// render, whatever it does.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Revealed {
    /// Which credential this is.
    pub name: String,
    /// The value, present only where the ask was confirmed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// What the operator is told before it appears, whether or not it appears.
    pub warning: String,
}

/// A proposed change, read against what is in force, and where it stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Review {
    /// The difference, as it would be applied.
    pub change: super::ConfigChange,
    /// What the change comes to on this machine, beyond the value it changes.
    ///
    /// Filled by whoever went and asked — the services where they file, the clients
    /// what they are fetching — and empty on every change that comes to nothing
    /// beyond its value. Carried on a staged proposal as well as an applied one: a
    /// review that withheld this until after the yes would be asking for a yes to
    /// something unstated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub findings: Option<super::Findings>,
    /// What proving the replacement credential came to, where one was proven.
    ///
    /// A replacement is proven against its live service before the credential it
    /// replaces is discarded, so this is present for exactly those settings and
    /// absent everywhere else.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<super::Validation>,
    /// Why nothing was written, where nothing was and the reason is not simply that
    /// somebody has yet to say yes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refusal: Option<String>,
    /// Where the proposal stands.
    pub stance: super::Stance,
}

/// How far a removal got, across the two services a household member exists on.
///
/// The media server is removed first and the request service second, because the
/// request service authenticates *through* the media server — so once the first is gone
/// they can do nothing either way, and a failure at the second leaves an account that
/// cannot sign in rather than somebody who can still watch.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Revoked {
    /// Both, which is what removal means.
    #[serde(rename = "everywhere")]
    Everywhere,
    /// The media server only, and the request service still holds an account.
    ///
    /// They can neither watch nor ask — the account left behind signs in through the one
    /// that is gone — but something is there that should not be, and the next run of this
    /// command takes it.
    #[serde(rename = "media-server-only")]
    MediaServerOnly,
    /// Nothing was removed, because nothing was confirmed.
    #[serde(rename = "nothing")]
    Nothing,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The hours the household is awake, declared once for every download client.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rhythm {
    /// When the household's day starts.
    pub from: String,
    /// When it ends, which may be the next morning.
    pub to: String,
}

/// Which of the two volumes a reading is about.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Role {
    /// Where the media and the downloads live.
    #[serde(rename = "data")]
    Data,
    /// Where the services keep their own configuration and databases.
    #[serde(rename = "services")]
    Services,
    /// Where the container engine keeps the images it pulls.
    #[serde(rename = "images")]
    Images,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where the container engine keeps what an update pulls, as read before it pulls.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "found")]
#[non_exhaustive]
pub enum Room {
    /// Measured on the volume the engine named as its own, with room to pull into.
    #[serde(rename = "measured")]
    Measured {
        /// The volume, as measured.
        volume: Box<super::Volume>,
    },
    /// The engine could not say how much room it has, so nothing establishes there is
    /// enough.
    #[serde(rename = "unverified")]
    Unverified {
        /// Why it could not be measured.
        reason: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Room, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Room {
    const TAG: Option<&str> = Some("found");
    const KNOWN: &[&str] = &["measured", "unverified"];
}

/// A directory everything lemonfiber keeps sits under.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Root {
    /// The directory itself.
    pub at: String,
    /// What lives under it, and what losing it would cost.
    pub what: String,
}

/// What one rotation came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Rotation {
    /// Every consumer, and how far the rotation reached it.
    pub consumers: Vec<super::Propagation>,
    /// Which credential was to be replaced.
    pub credential: String,
    /// The offer a replacement that takes one answers, where this reading named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// What became of the replacement.
    pub settled: super::Settled,
}

/// How a run-and-exit service's last run exited.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum RunHealth {
    /// It has not run yet.
    #[serde(rename = "not-run")]
    NotRun,
    /// It exited zero.
    #[serde(rename = "succeeded")]
    Succeeded,
    /// It exited non-zero, or ended before it exited.
    #[serde(rename = "failed")]
    Failed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What `lemonfiber run` came to for one service.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct RunReport {
    /// Whether a time fell due, a run was owed or one was asked for at once, so it ran or
    /// would have.
    pub due: bool,
    /// Why nothing was looked at, where something held it back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// The run, where one went.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<super::ScheduledRun>,
    /// Whether nothing was run because this was a rehearsal.
    pub rehearsed: bool,
    /// The service.
    pub service: String,
    /// How many times fell due while that run was still going, each skipped.
    pub skipped: u32,
}

/// A backup or restore running now.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum RunningCopy {
    /// Writing as fast as it can.
    #[serde(rename = "working")]
    Working {
        /// The name an accepting reply gave the work, where one did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        job: Option<String>,
        /// The area being written now, named.
        part: String,
        /// What it copies.
        scope: Box<super::CopiedScope>,
        /// When it started.
        started: Box<super::Instant>,
        /// Whether it is a backup or a restore.
        what: Box<super::CopyWhat>,
        /// The bytes it will write.
        whole: u64,
        /// The bytes written so far.
        written: u64,
    },
    /// Held to the operator's limit.
    #[serde(rename = "paced")]
    Paced {
        /// The name an accepting reply gave the work, where one did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        job: Option<String>,
        /// The limit, in bytes a second.
        limit: u64,
        /// The area being written now, named.
        part: String,
        /// What it copies.
        scope: Box<super::CopiedScope>,
        /// When it started.
        started: Box<super::Instant>,
        /// Whether it is a backup or a restore.
        what: Box<super::CopyWhat>,
        /// The bytes it will write.
        whole: u64,
        /// The bytes written so far.
        written: u64,
    },
    /// Nothing written for the minutes the operator's setting holds.
    #[serde(rename = "stalled")]
    Stalled {
        /// The name an accepting reply gave the work, where one did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        job: Option<String>,
        /// The area being written now, named.
        part: String,
        /// What it copies.
        scope: Box<super::CopiedScope>,
        /// When it started.
        started: Box<super::Instant>,
        /// Whether it is a backup or a restore.
        what: Box<super::CopyWhat>,
        /// The bytes it will write.
        whole: u64,
        /// The bytes written so far.
        written: u64,
        /// The instant it last wrote.
        wrote: Box<super::Instant>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<RunningCopy, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for RunningCopy {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &["working", "paced", "stalled"];
}
