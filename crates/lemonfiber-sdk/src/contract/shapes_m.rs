/// The service manager a machine has, or the absence of one lemonfiber configures.
///
/// The absence is the default, because a machine nobody has told is a machine
/// nothing is known about, and guessing at a manager is how a report comes to
/// claim a platform it never asked.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Manager {
    /// macOS, through a launch agent in the operator's own login session.
    #[serde(rename = "launchd")]
    Launchd,
    /// Linux, through a user service in the operator's own session.
    #[serde(rename = "systemd")]
    Systemd,
    /// Windows, through a task in the operator's own Task Scheduler.
    #[serde(rename = "task-scheduler")]
    TaskScheduler,
    /// A platform lemonfiber does not configure.
    #[serde(rename = "unsupported")]
    Unsupported,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What a pass decided for one match.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "state")]
#[non_exhaustive]
pub enum MatchDecision {
    /// Added to the torrent client, seeding from the files on disk.
    #[serde(rename = "added")]
    Added {
        /// How.
        kind: Box<super::CrossSeedLink>,
        /// The link it formed.
        link: String,
    },
    /// What a dry run would add.
    #[serde(rename = "would-add")]
    WouldAdd,
    /// The layout differs, as an enclosing folder on one side only does.
    #[serde(rename = "near-miss")]
    NearMiss {
        /// The difference, in the tool's words.
        difference: String,
    },
    /// Only part of the data matches.
    #[serde(rename = "partial")]
    Partial {
        /// Each piece the household does not hold.
        missing: Vec<String>,
    },
    /// Left alone.
    #[serde(rename = "skipped")]
    Skipped {
        /// The exclusion, or the tracker it already seeds on, in the tool's words.
        why: String,
    },
    /// Refused, because the source and the link are not on one filesystem.
    #[serde(rename = "refused")]
    Refused {
        /// Where the link would have formed.
        link: String,
        /// The source.
        source: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<MatchDecision, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for MatchDecision {
    const TAG: Option<&str> = Some("state");
    const KNOWN: &[&str] = &[
        "added",
        "would-add",
        "near-miss",
        "partial",
        "skipped",
        "refused",
    ];
}

/// One local item a pass matched, and each match.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MatchedItem {
    /// The item, as the torrent client names it.
    pub item: String,
    /// Each match.
    pub matches: Vec<super::CrossSeedMatch>,
}

/// The two kinds of video a household files by resolution.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MediaKind {
    /// Television: series, seasons and episodes.
    #[serde(rename = "tv")]
    Tv,
    /// Film.
    #[serde(rename = "movies")]
    Movies,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The kinds of thing a household holds.
///
/// Named rather than passed through as the server's own word, because a surface
/// drawing "Series" against one server and "tvshow" against another would be
/// rendering a detail of which server this household runs.
///
/// `Medium` rather than `Kind`, `Holding` or `Sort`: this product already calls the two
/// request services a [`crate::media::Kind`], a request's suspension a
/// [`crate::service::asking::Holding`], and what one line of a manifest is a
/// `uninstall::Sort` — and one word meaning two things in one vocabulary is how a
/// reader comes to trust the wrong one. The contract flattens every type name into one
/// namespace, so a clash there is a clash for anything reading it by name.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Medium {
    /// One film.
    #[serde(rename = "film")]
    Film,
    /// A television series, rather than one episode of one.
    #[serde(rename = "series")]
    Series,
    /// One episode of a series.
    #[serde(rename = "episode")]
    Episode,
    /// Something the server holds that is neither, and is not hidden for that.
    #[serde(rename = "other")]
    Other,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One entry in an archive's contents listing.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Member {
    /// Where it sits inside the archive.
    pub archive_path: String,
    /// What it is, in the operator's terms.
    pub label: String,
}

/// What one member may watch, in the household's own words.
///
/// Read off the media server's account rather than kept here: that is where access is
/// decided, and a second copy is a copy able to disagree.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MemberAccess {
    /// Whether the account administers the media server.
    pub administrator: bool,
    /// The highest rating they may watch, where the operator set a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_limit: Option<u32>,
    /// Whether the account is switched off — held, but unable to sign in.
    pub disabled: bool,
    /// Every library, rather than a chosen few. The ordinary case.
    pub every_library: bool,
    /// The libraries they may watch where it is not every one, by the names the
    /// operator gave them — or by the server's identifiers where the library list
    /// could not be read, which a finding says.
    pub libraries: Vec<String>,
    /// What that limit comes to in the certificates this media server names, in the
    /// operator's own country. Absent where no limit is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rated: Option<super::Rated>,
    /// What they are held to, in one word — including where what they may watch and
    /// what they may ask for disagree.
    pub restriction: super::Restriction,
    /// What becomes of content the media server has no rating for.
    ///
    /// Said either way, because an unexplained absence is the thing this answers: a
    /// restricted member missing half the library is either this setting or a defect,
    /// and an operator cannot tell which from silence.
    pub unrated: super::Unrated,
}

/// One of a household member's own acts a service the stack runs can stall.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MemberAct {
    /// Playing what the house holds.
    #[serde(rename = "play")]
    Play,
    /// Asking for something.
    #[serde(rename = "ask")]
    Ask,
    /// Watching live TV.
    #[serde(rename = "live-tv")]
    LiveTv,
    /// Signing in.
    #[serde(rename = "sign-in")]
    SignIn,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What one member may ask for, where the request service could be asked.
///
/// Both counts, because the service keeps them apart and folding them would report a
/// household as within its limit while the half that matters is spent: television is
/// counted a season at a time, so one ask for a six-season series spends six.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MemberAsking {
    /// Films, counted one to a request.
    pub films: super::Counted,
    /// When the count next lets go of something, so one more becomes possible.
    ///
    /// Absent where nothing limits them, and where the request service's own dates
    /// could not be read — an invented one would be a promise about a day on which
    /// nothing happens. The period is a window that rolls rather than a month that
    /// ends, so this is the moment their earliest counted request ages out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frees_up: Option<super::Instant>,
    /// What happens to what they ask for.
    pub policy: super::Policy,
    /// Where they stand against what their period allows, taken over both counts.
    pub standing: super::AskingStanding,
    /// Television, counted one to a season.
    pub television: super::Counted,
}

/// A lock the media server put on somebody's account for wrong passwords.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MemberLocked {
    /// When it was locked.
    pub at: super::Instant,
    /// The same in words every surface can show, holding no moment.
    pub said: String,
    /// How the lock stands.
    pub standing: super::LockedHow,
    /// Until when no password opens it.
    pub until: super::Instant,
}

/// One thing a household member asked for, and where it stands in their words.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MemberRequest {
    /// The other members an ask the core keeps is also for, by name, where more than one
    /// member asked for it: one ask, ruled on once for all of them. Only on the
    /// household's whole list; a member's own read never names anybody else who asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub also_asked: Option<Vec<String>>,
    /// When the title arrived on the media server, as the request service says. Absent,
    /// not null, until it is there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrived: Option<super::Instant>,
    /// When it was asked for, where the request service or the core says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<super::Instant>,
    /// About how much room it will want, at the quality in force.
    ///
    /// A guess and labelled as one — see [`crate::asking::Estimate`]. Absent where the
    /// request service names a kind this build does not know, since there is nothing to
    /// guess the length of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimate: Option<super::Estimate>,
    /// The reference it is named by again when somebody rules on it: the number the
    /// request service files it under (`42`), `tv-<n>` or `movies-<n>` for an ask the core
    /// keeps until it files it as the request service's owner, or `music-<n>` or
    /// `books-<n>` for an ask for music or books the core keeps itself.
    pub id: String,
    /// The kind of title it asks for: a series, a film, music or books. Absent, not
    /// null, where the request service names a kind this build does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<super::TitleKind>,
    /// What kind of thing it is — a series, a film — in the household's own words.
    /// Absent where the request service names a kind this build does not know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media: Option<String>,
    /// Why it was turned down, where it was turned down from here.
    ///
    /// **The request service keeps none**, so this is lemonfiber's own record and is
    /// said to be — a reason presented as delivered would end the operator's job at
    /// exactly the point it begins. Absent on a request nobody has refused, and on one
    /// refused in the request service itself, where there are no words to report and
    /// inventing some would put them in somebody's mouth.
    ///
    /// Whether the words were carried to the person who asked is the record's own
    /// `told`, which is why the two travel together: what an operator does next turns
    /// on it, and a reason read without it is a reason of unknown standing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<super::Refused>,
    /// The identifier the media server holds the title under, which is the one the held
    /// read names it by, so a request that has arrived can be found on the shelf. Absent,
    /// not null, until it is there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shelf_id: Option<String>,
    /// Where the request stands, or absent where the request service reports a status
    /// this build does not know rather than guessing it into the nearest word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<super::RequestState>,
    /// What it is called: from the library of the service filing it, where it has been
    /// told about it and that library could be read, and otherwise from the request
    /// service's own record of the title. Absent where neither names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What an ask for music or books asks for: one album or book, or a whole artist,
    /// author or series. Absent, not null, on a series or a film.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<super::TitleUnit>,
    /// How many whole days it has been waiting on somebody, where it is waiting at all
    /// and the service's own date could be read.
    ///
    /// Only on the ones nobody has ruled on. A request already answered has not been
    /// waiting since it was made, and a figure beside one would be counting the wrong
    /// thing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_days: Option<u64>,
    /// The year that title came out, where the service that named it knows one. Absent,
    /// not null, otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<u16>,
}

/// Where one member's account stands.
///
/// **Switched off is its own answer rather than a flag beside another.** An account the
/// media server switched off after too many wrong passwords reads, on every other field,
/// exactly like one that works — and the person holding it has only been told their
/// password is wrong. What unlocks it is a reissue, which is the operator's to do, so the
/// operator is the one who has to be able to see it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MemberStanding {
    /// Offered, and the offer still stands: nobody has set a password yet.
    #[serde(rename = "invited")]
    Invited,
    /// Offered, and the offer ran out before anybody claimed it. The stack takes it back
    /// within a minute. An account lemonfiber made that nobody was in is removed, where the
    /// media server tells that nobody chose a password, and still listed as this until the
    /// next invitation. Any other is switched off and kept.
    #[serde(rename = "expired")]
    Expired,
    /// Offered, and the person refused it at its decline address. The account is kept,
    /// switched off, until the operator removes it or reissues it; no sweep takes it
    /// back as run out.
    #[serde(rename = "declined")]
    Declined,
    /// A member, or an account nobody has claimed that is no invitation of lemonfiber's.
    #[serde(rename = "active")]
    Active,
    /// Switched off — by the operator, or by the media server after too many wrong
    /// passwords. The account and what they watched are kept, and a reissue switches
    /// it back on.
    #[serde(rename = "suspended")]
    Suspended,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One repair, and what became of it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Mended {
    /// How it turned out, once the check was asked again.
    pub outcome: super::RepairOutcome,
    /// What was proposed.
    pub repair: super::Repair,
}

/// What the stack itself moved in a calendar month, and what that leaves out.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Metered {
    /// Bytes pulled down, as far as the clients count them.
    pub down: u64,
    /// What this count does not include, always said.
    pub excludes: String,
    /// What is known to be missing from the count itself, where anything is.
    pub incomplete: Vec<String>,
    /// The month, as the client that dated the figures dates them.
    pub month: String,
    /// Bytes given back.
    pub up: u64,
}

/// One dashboard, its panels drawn over a range for the web surface.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsDashboard {
    /// What it is named by.
    pub name: String,
    /// Its panels, in order.
    pub panels: Vec<super::MetricsPanel>,
    /// The whole seconds it is drawn over, ending now.
    pub range: u64,
    /// The whole seconds between its points.
    pub step: u64,
    /// What it is titled.
    pub title: String,
}

/// One dashboard generated from the stack, as it stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsDashboardStanding {
    /// Where the web surface draws it, opened as it is: the address pairing material
    /// carries, then `/metrics/<name>`. Absent where the surface has not been served
    /// encrypted on the household network.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Whether its file was changed by hand, or is gone, since it was last written.
    pub drifted: bool,
    /// Each of its panels that draws nothing from the store, by its title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub empty: Option<Vec<String>>,
    /// What it is named by.
    pub name: String,
    /// What it is titled.
    pub title: String,
}

/// One panel of a dashboard, drawn.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsPanel {
    /// The query it draws.
    pub query: String,
    /// Each series it draws.
    pub series: Vec<super::MetricsSeries>,
    /// What it is titled.
    pub title: String,
    /// Why it draws nothing, where its query was refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// One point of a series.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsPoint {
    /// When, in whole Unix seconds.
    pub at: u64,
    /// Its value, always finite.
    pub value: f64,
}

/// The renderer settled in the stack.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsRenderer {
    /// Each dashboard it held outside the generated ones, changed from them, or did not hold,
    /// as its last proof found, by its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drifted: Option<Vec<String>>,
    /// The plugin filling `metrics.render`, by its id.
    pub service: String,
}

/// Where the metrics pipeline stands, and what a metrics command did with it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsReport {
    /// The bytes the store holds.
    pub bytes: u64,
    /// Each dashboard generated from the stack.
    pub dashboards: Vec<super::MetricsDashboardStanding>,
    /// Whether this machine runs the scraper.
    pub hosted: bool,
    /// How many days are kept.
    pub keep_days: u32,
    /// The bytes the store is projected to hold: the bytes a day over the last seven days,
    /// over the days kept.
    pub projected_bytes: u64,
    /// Whether the pipeline works, as its last proof found.
    pub proof: super::Proof,
    /// Whether this was a rehearsal: a scrape asked for scrapes nothing.
    pub rehearsed: bool,
    /// The renderer, where one is settled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub renderer: Option<super::MetricsRenderer>,
    /// Where it stands.
    pub state: super::MetricsState,
    /// Each service in the stack, scraped or unmonitored.
    pub targets: Vec<super::MetricsTarget>,
    /// Why no dashboard carries an address, and how to serve the web surface so each does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unaddressed: Option<String>,
}

/// One series a panel draws.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsSeries {
    /// Its labels.
    pub labels: std::collections::BTreeMap<String, String>,
    /// Its points, oldest first; a value that is not a finite number is not drawn.
    pub points: Vec<super::MetricsPoint>,
}

/// Where the metrics pipeline stands.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MetricsState {
    /// No service in the stack declares an exporter, so nothing is scraped.
    #[serde(rename = "unconfigured")]
    Unconfigured,
    /// Every target answered its last scrape and every series it declares is present.
    #[serde(rename = "healthy")]
    Healthy,
    /// A target is down or a series it declares is missing; the targets name which.
    #[serde(rename = "partial")]
    Partial,
    /// No sample is newer than two scrape intervals.
    #[serde(rename = "stale")]
    Stale,
    /// The store cannot be written, so nothing scraped is kept.
    #[serde(rename = "unconfigured-store")]
    UnconfiguredStore,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One service in the stack, as the metrics pipeline holds it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MetricsTarget {
    /// How many series past the most a target keeps its scrapes read today, dropped.
    pub dropped: u64,
    /// When it was last scraped; absent where it never has been or declares no exporter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_scrape: Option<super::Instant>,
    /// Each series it declares that its last scrape did not hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<Vec<String>>,
    /// The service, by its id.
    pub service: String,
    /// Whether it answered its last scrape, or declares no exporter.
    pub state: super::TargetState,
    /// Why its last scrape failed, where it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What is already on this machine, before anything is proposed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MigrationReport {
    /// Where each service would listen to run beside the existing setup.
    pub beside: Vec<super::MovedReport>,
    /// What adopting each recognised service would come to, by service name.
    pub carrying: Vec<super::CarryingReport>,
    /// Ports wanted by lemonfiber that an existing service already holds.
    pub conflicts: Vec<super::ConflictReport>,
    /// What the existing layout costs where it cannot hold a hardlink, absent where
    /// it can.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linking: Option<super::LinkingReport>,
    /// What may be done about what was found, least destructive first.
    pub modes: Vec<super::ModeReport>,
    /// What no migration carries across, whatever mode it runs in.
    pub not_carried: Vec<super::UnsupportedReport>,
    /// Whether the engine answered at all.
    ///
    /// False means the survey found nothing because it could not look, which is a
    /// different answer from finding nothing, and the only one that must never be
    /// read as an empty machine.
    pub read: bool,
    /// Existing projects, by project name.
    pub standing: Vec<super::StandingReport>,
    /// What was found and cannot be adopted.
    pub unsupported: Vec<super::UnsupportedReport>,
}

/// A key minted, with everything a client on another machine needs to use it.
///
/// The only document that ever carries the secret. Every surface that renders it does so
/// once, and nothing here writes it down.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MintedKey {
    /// Where a client on another machine reaches the stack: the `https` address it was
    /// last served at on the network. Absent where it has never been served that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// What is worth knowing before handing the key over, where anything is: how to
    /// serve the stack so another machine can reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caution: Option<String>,
    /// What it reads of the services' logs, in one sentence. Absent for a member's key, which
    /// reads none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs: Option<String>,
    /// The name it was minted under.
    pub name: String,
    /// The certificate that address presents: SHA-256 over its DER encoding, in
    /// lower-case hex. A client off this machine pins it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
    /// What the minter said it is for.
    pub purpose: super::KeyPurpose,
    /// What it admits: `read`, `act` or `member:<name>`.
    pub scope: String,
    /// The secret, sent in `X-Lemonfiber-Token`. It is not shown again.
    pub secret: super::Secret,
}

impl std::fmt::Debug for MintedKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("MintedKey")
            .field("address", &self.address)
            .field("caution", &self.caution)
            .field("logs", &self.logs)
            .field("name", &self.name)
            .field("pin", &self.pin)
            .field("purpose", &self.purpose)
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

/// A wake that came to nothing.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MissedWake {
    /// When it did, in seconds since the Unix epoch.
    pub at: super::Instant,
    /// Why, in the stack's words.
    pub why: String,
}

/// One tracked item that lacks a wanted language.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MissingSubtitles {
    /// The item.
    pub item: super::SubtitledItem,
    /// Each wanted language it lacks, as ISO 639-1 codes.
    pub languages: Vec<String>,
}

/// One thing an operator may do about a setup already here.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ModeReport {
    /// Whether carrying it out stops or alters what is already running.
    pub disturbs: bool,
    /// The word an operator types for it.
    pub mode: String,
    /// Whether it is offered already chosen. Only adopting is.
    pub preselected: bool,
    /// What choosing it would come to, in the operator's terms.
    pub what: String,
}

/// Which way a condition went.
///
/// Both directions are worth saying and neither is worth saying twice. An operator
/// told a disk filled up and never told it was resolved goes on believing it — so
/// resolution is an alert in its own right rather than the absence of one.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Moment {
    /// It started.
    #[serde(rename = "onset")]
    Onset,
    /// It stopped, having previously started.
    #[serde(rename = "resolved")]
    Resolved,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// How a monitor checks what it watches.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MonitorKind {
    /// An HTTP request answered with a success.
    #[serde(rename = "http")]
    Http,
    /// An HTTP request whose answer holds a word.
    #[serde(rename = "keyword")]
    Keyword,
    /// A TCP port that takes a connection.
    #[serde(rename = "port")]
    Port,
    /// A host that answers a ping.
    #[serde(rename = "ping")]
    Ping,
    /// A name that resolves.
    #[serde(rename = "dns")]
    Dns,
    /// A container that runs.
    #[serde(rename = "docker")]
    Docker,
    /// A check-in expected each interval.
    #[serde(rename = "heartbeat")]
    Heartbeat,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What an update of the stack brings to the copy this build pins: a part taking the place
/// of the stack's own service of its id, or, where [`Self::from`] says so, a plugin
/// installed at another copy.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MoveOffered {
    /// Every approval its install's reading lists, each given apart from the offer, where
    /// an update read its install.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approvals: Option<Vec<String>>,
    /// Each service the update moves to another version of what it runs, with what taking
    /// that step means, where an update read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<Vec<super::UpdateChange>>,
    /// The part's adapter that writes the configuration the service reads, where one does:
    /// it runs only once the move is taken, so until then the service starts without what
    /// that configuration holds, the credentials it reaches other services with included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub configured_by: Option<String>,
    /// The version installed, where the plugin is installed at another copy than the one
    /// this build pins and is updated rather than moved in place, with what it runs where the
    /// two carry one number and an update read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Each service of its own that taking it stops, running or not: after an update's backup,
    /// once more until the new copy runs. Empty where an update did not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interrupts: Option<Vec<String>>,
    /// The plugin the bundle installs.
    pub plugin: String,
    /// The stack's own service it would take the place of, under the same container name,
    /// configuration directory, data and names; for a plugin installed already, its first
    /// service.
    pub service: String,
    /// The lemonfiber release the installed copy came with, where one pinned it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipped_in: Option<String>,
    /// Every service its install has take a privileged shape, with what the shape gives,
    /// where an update read its install.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taking: Option<Vec<super::PluginTaking>>,
    /// Why the installed copy is not trusted any more, where it was withdrawn: it is handed
    /// no credential until it is updated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<String>,
}

/// Where one service would listen to run beside what is already here.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MovedReport {
    /// The port it would ordinarily take.
    pub from: u16,
    /// The lemonfiber service being moved.
    pub service: String,
    /// The port it would take instead.
    pub to: u16,
}

/// One audio-format choice in force, for media that has no resolution — the same
/// question as a [`PresetChoice`], answered in format terms rather than resolution.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MusicChoice {
    /// The format's plain-language name.
    pub format: String,
    /// What it means, in the operator's terms.
    pub means: String,
    /// The practical caveat worth knowing — playing it, or finding it.
    pub note: String,
    /// What this applies to — `music`.
    pub scope: String,
    /// Roughly how much disk an hour of it takes.
    pub size_per_hour: String,
    /// The audio format it targets, in plain terms.
    pub targets: String,
}

/// What choosing an audio format for music did: the choice, whether it was recorded
/// or only rehearsed, and — once recorded — what became of applying it to the music
/// service.
///
/// Music has no resolution and no community profile to lean on, so unlike a resolution
/// preset the choice is carried straight to the service through its API. The choice is
/// still recorded first, so it is remembered even when the service cannot be reached.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct MusicReport {
    /// What the choice changes, in the stack's words.
    pub changes: String,
    /// The format chosen, what it means, and what it costs.
    pub choice: super::MusicChoice,
    /// Whether the choice was recorded, or only rehearsed.
    pub disposition: super::Disposition,
    /// What became of applying it to the music service, or `None` for a rehearsal
    /// that applied nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<super::Triggered>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
}

/// What a member asks a curator of music for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum MusicUnit {
    /// One album: a release group.
    #[serde(rename = "album")]
    Album,
    /// A whole artist: every album, and those that come later.
    #[serde(rename = "artist")]
    Artist,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
