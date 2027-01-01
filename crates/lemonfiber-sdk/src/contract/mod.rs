//! The lemonfiber web API's shapes, reads, actions, refusals and event kinds, generated
//! from the contract artefact taken from the lemonfiber revision [`REVISION`] names.
//! `just generate` writes this module, and CI refuses it where it differs from
//! what that writes.

mod action_names;
mod actions_a;
mod actions_b;
mod actions_c;
mod actions_d;
mod actions_f;
mod actions_g;
mod actions_h;
mod actions_i;
mod actions_l;
mod actions_m;
mod actions_n;
mod actions_p;
mod actions_q;
mod actions_r;
mod actions_s;
mod actions_t;
mod actions_u;
mod actions_w;
#[cfg(test)]
pub(crate) mod concealed;
pub mod events;
pub mod household_words;
pub mod key_callable;
mod reads_a;
mod reads_b;
mod reads_c;
mod reads_e;
mod reads_f;
mod reads_g;
mod reads_h;
mod reads_i;
mod reads_l;
mod reads_m;
mod reads_n;
mod reads_o;
mod reads_p;
mod reads_q;
mod reads_r;
mod reads_s;
mod reads_t;
mod reads_u;
mod reads_v;
mod reads_w;
mod refusal_list;
mod refusals_admit;
mod refusals_announce;
mod refusals_ask;
mod refusals_automation;
mod refusals_backup;
mod refusals_bundle;
mod refusals_cleanup;
mod refusals_cred;
mod refusals_device;
mod refusals_form;
mod refusals_gone;
mod refusals_host;
mod refusals_invite;
mod refusals_kept;
mod refusals_key;
mod refusals_life;
mod refusals_metrics;
mod refusals_migrate;
mod refusals_notify;
mod refusals_pair;
mod refusals_play;
mod refusals_plugin;
mod refusals_push;
mod refusals_quota;
mod refusals_rate;
mod refusals_read;
mod refusals_rehearse;
mod refusals_remove;
mod refusals_repair;
mod refusals_restore;
mod refusals_serve;
mod refusals_setting;
mod refusals_setup;
mod refusals_space;
mod refusals_stack;
mod refusals_storage;
mod refusals_undo;
mod refusals_update;
mod refusals_wire;
mod refusals_wish;
mod refusals_word;
mod refusals_xseed;
pub mod routes;
mod shapes_a_1;
pub use shapes_a_1::*;
mod shapes_a_2;
pub use shapes_a_2::*;
mod shapes_b;
pub use shapes_b::*;
mod shapes_c_1;
pub use shapes_c_1::*;
mod shapes_c_2;
pub use shapes_c_2::*;
mod shapes_d;
pub use shapes_d::*;
mod shapes_e;
pub use shapes_e::*;
mod shapes_f;
pub use shapes_f::*;
mod shapes_g;
pub use shapes_g::*;
mod shapes_h;
pub use shapes_h::*;
mod shapes_i;
pub use shapes_i::*;
mod shapes_j;
pub use shapes_j::*;
mod shapes_k;
pub use shapes_k::*;
mod shapes_l;
pub use shapes_l::*;
mod shapes_m;
pub use shapes_m::*;
mod shapes_n;
pub use shapes_n::*;
mod shapes_o;
pub use shapes_o::*;
mod shapes_p_1;
pub use shapes_p_1::*;
mod shapes_p_2;
pub use shapes_p_2::*;
mod shapes_p_3;
pub use shapes_p_3::*;
mod shapes_p_4;
pub use shapes_p_4::*;
mod shapes_q;
pub use shapes_q::*;
mod shapes_r_1;
pub use shapes_r_1::*;
mod shapes_r_2;
pub use shapes_r_2::*;
mod shapes_s_1;
pub use shapes_s_1::*;
mod shapes_s_2;
pub use shapes_s_2::*;
mod shapes_s_3;
pub use shapes_s_3::*;
mod shapes_s_4;
pub use shapes_s_4::*;
mod shapes_t;
pub use shapes_t::*;
mod shapes_u_1;
pub use shapes_u_1::*;
mod shapes_u_2;
pub use shapes_u_2::*;
mod shapes_v;
pub use shapes_v::*;
mod shapes_w;
pub use shapes_w::*;
mod shapes_z;
pub use shapes_z::*;

/// Every read the web API serves: a struct for each, holding what it takes.
pub mod reads {
    pub use super::reads_a::*;
    pub use super::reads_b::*;
    pub use super::reads_c::*;
    pub use super::reads_e::*;
    pub use super::reads_f::*;
    pub use super::reads_g::*;
    pub use super::reads_h::*;
    pub use super::reads_i::*;
    pub use super::reads_l::*;
    pub use super::reads_m::*;
    pub use super::reads_n::*;
    pub use super::reads_o::*;
    pub use super::reads_p::*;
    pub use super::reads_q::*;
    pub use super::reads_r::*;
    pub use super::reads_s::*;
    pub use super::reads_t::*;
    pub use super::reads_u::*;
    pub use super::reads_v::*;
    pub use super::reads_w::*;
}

/// Every action the web API takes: a struct for each, holding its arguments.
pub mod actions {
    pub use super::action_names::NAMES;
    pub use super::actions_a::*;
    pub use super::actions_b::*;
    pub use super::actions_c::*;
    pub use super::actions_d::*;
    pub use super::actions_f::*;
    pub use super::actions_g::*;
    pub use super::actions_h::*;
    pub use super::actions_i::*;
    pub use super::actions_l::*;
    pub use super::actions_m::*;
    pub use super::actions_n::*;
    pub use super::actions_p::*;
    pub use super::actions_q::*;
    pub use super::actions_r::*;
    pub use super::actions_s::*;
    pub use super::actions_t::*;
    pub use super::actions_u::*;
    pub use super::actions_w::*;
}

/// Every code a refusal may carry, with the status it is answered with.
pub mod refusals {
    pub use super::refusal_list::ALL;
    pub use super::refusals_admit::*;
    pub use super::refusals_announce::*;
    pub use super::refusals_ask::*;
    pub use super::refusals_automation::*;
    pub use super::refusals_backup::*;
    pub use super::refusals_bundle::*;
    pub use super::refusals_cleanup::*;
    pub use super::refusals_cred::*;
    pub use super::refusals_device::*;
    pub use super::refusals_form::*;
    pub use super::refusals_gone::*;
    pub use super::refusals_host::*;
    pub use super::refusals_invite::*;
    pub use super::refusals_kept::*;
    pub use super::refusals_key::*;
    pub use super::refusals_life::*;
    pub use super::refusals_metrics::*;
    pub use super::refusals_migrate::*;
    pub use super::refusals_notify::*;
    pub use super::refusals_pair::*;
    pub use super::refusals_play::*;
    pub use super::refusals_plugin::*;
    pub use super::refusals_push::*;
    pub use super::refusals_quota::*;
    pub use super::refusals_rate::*;
    pub use super::refusals_read::*;
    pub use super::refusals_rehearse::*;
    pub use super::refusals_remove::*;
    pub use super::refusals_repair::*;
    pub use super::refusals_restore::*;
    pub use super::refusals_serve::*;
    pub use super::refusals_setting::*;
    pub use super::refusals_setup::*;
    pub use super::refusals_space::*;
    pub use super::refusals_stack::*;
    pub use super::refusals_storage::*;
    pub use super::refusals_undo::*;
    pub use super::refusals_update::*;
    pub use super::refusals_wire::*;
    pub use super::refusals_wish::*;
    pub use super::refusals_word::*;
    pub use super::refusals_xseed::*;
}

/// The wire version this contract describes.
pub const API_VERSION: u32 = 1;

/// The lemonfiber revision this contract was taken from.
pub const REVISION: &str = "3323ed5be1e6f10ee9e9b5cf4bcb0256bc2bface";

/// Every kind the contract describes.
pub const KINDS: &[&str] = &[
    "administrator-reset",
    "admission",
    "adoption",
    "alert",
    "alerts",
    "announce",
    "approval",
    "archives",
    "askable",
    "askable-kinds",
    "asked",
    "automations",
    "backup",
    "bandwidth",
    "beside",
    "boot",
    "bundle",
    "caller",
    "capabilities",
    "catalogue",
    "certificate",
    "channels",
    "cleanup",
    "clients",
    "config",
    "copying",
    "credentials",
    "cross-seed",
    "dashboard",
    "device-challenge",
    "device-key",
    "device-key-metadata",
    "device-keys",
    "doctor",
    "ended",
    "error",
    "forms",
    "front-door",
    "glossary",
    "grant",
    "guide",
    "handoff",
    "held",
    "history",
    "hosting",
    "household",
    "import",
    "in-flight",
    "invitation",
    "job",
    "key-claim",
    "keys",
    "lifecycle",
    "log",
    "logs",
    "logs-exported",
    "metrics",
    "metrics-dashboard",
    "migration",
    "minted-key",
    "music",
    "news",
    "news-items",
    "notify",
    "notify-heard",
    "notify-mine",
    "outbound",
    "pairing",
    "part-way",
    "password",
    "pausing",
    "play",
    "playback-stats",
    "playing",
    "plugin-catalogue",
    "plugin-claims",
    "plugin-conformance",
    "plugin-provenance",
    "plugin-recording",
    "plugins",
    "preview",
    "provenance",
    "pull",
    "push-endpoint",
    "push-endpoints",
    "push-key",
    "quality",
    "queue",
    "ran",
    "removal",
    "renewed",
    "repair",
    "replacement",
    "replay",
    "reset",
    "restore",
    "seed",
    "self-update",
    "served",
    "settings",
    "settled",
    "setup",
    "sign-in-code",
    "signed-out",
    "space",
    "stack",
    "standing",
    "start",
    "status",
    "step",
    "stop-seeding",
    "stored",
    "stuck",
    "substitution",
    "subtitle-flag",
    "subtitle-languages",
    "subtitles",
    "title",
    "trace",
    "tuned",
    "undo",
    "uninstall",
    "untuned",
    "update",
    "upgrade",
    "upkeep",
    "version",
    "viewing-history",
    "wake",
    "walkthrough",
    "walkthrough-offer",
    "watch",
    "watched",
    "watcher",
    "wiring",
    "wizard",
    "word",
];

/// The data of an envelope, typed by its kind.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "data")]
#[non_exhaustive]
pub enum Payload {
    /// The `administrator-reset` kind.
    #[serde(rename = "administrator-reset")]
    AdministratorReset(Box<AdministratorReset>),
    /// The `admission` kind.
    #[serde(rename = "admission")]
    Admission(Box<Admitted>),
    /// The `adoption` kind.
    #[serde(rename = "adoption")]
    Adoption(Box<AdoptReport>),
    /// The `alert` kind.
    #[serde(rename = "alert")]
    Alert(Box<Alert>),
    /// The `alerts` kind.
    #[serde(rename = "alerts")]
    Alerts(Box<AlertReport>),
    /// The `announce` kind.
    #[serde(rename = "announce")]
    Announce(Box<AnnounceReport>),
    /// The `approval` kind.
    #[serde(rename = "approval")]
    Approval(Box<ApprovalReport>),
    /// The `archives` kind.
    #[serde(rename = "archives")]
    Archives(Box<Listing>),
    /// The `askable` kind.
    #[serde(rename = "askable")]
    Askable(Box<AskableReport>),
    /// The `askable-kinds` kind.
    #[serde(rename = "askable-kinds")]
    AskableKinds(Box<AskableKindsReport>),
    /// The `asked` kind.
    #[serde(rename = "asked")]
    Asked(Box<AskedReport>),
    /// The `automations` kind.
    #[serde(rename = "automations")]
    Automations(Box<AutomationsReport>),
    /// The `backup` kind.
    #[serde(rename = "backup")]
    Backup(Box<BackupReport>),
    /// The `bandwidth` kind.
    #[serde(rename = "bandwidth")]
    Bandwidth(Box<Sharing>),
    /// The `beside` kind.
    #[serde(rename = "beside")]
    Beside(Box<BesideReport>),
    /// The `boot` kind.
    #[serde(rename = "boot")]
    Boot(Box<BootReport>),
    /// The `bundle` kind.
    #[serde(rename = "bundle")]
    Bundle(Box<Bundle>),
    /// The `caller` kind.
    #[serde(rename = "caller")]
    Caller(Box<Calling>),
    /// The `capabilities` kind.
    #[serde(rename = "capabilities")]
    Capabilities(Box<Capabilities>),
    /// The `catalogue` kind.
    #[serde(rename = "catalogue")]
    Catalogue(Box<CatalogueReport>),
    /// The `certificate` kind.
    #[serde(rename = "certificate")]
    Certificate(Box<CertificateReport>),
    /// The `channels` kind.
    #[serde(rename = "channels")]
    Channels(Box<ChannelsReport>),
    /// The `cleanup` kind.
    #[serde(rename = "cleanup")]
    Cleanup(Box<CleanupReport>),
    /// The `clients` kind.
    #[serde(rename = "clients")]
    Clients(Box<Guidance>),
    /// The `config` kind.
    #[serde(rename = "config")]
    Config(Box<ConfigReport>),
    /// The `copying` kind.
    #[serde(rename = "copying")]
    Copying(Box<CopyingReport>),
    /// The `credentials` kind.
    #[serde(rename = "credentials")]
    Credentials(Box<Inventory>),
    /// The `cross-seed` kind.
    #[serde(rename = "cross-seed")]
    CrossSeed(Box<CrossSeedReport>),
    /// The `dashboard` kind.
    #[serde(rename = "dashboard")]
    Dashboard(Box<Snapshot>),
    /// The `device-challenge` kind.
    #[serde(rename = "device-challenge")]
    DeviceChallenge(Box<DeviceChallenge>),
    /// The `device-key` kind.
    #[serde(rename = "device-key")]
    DeviceKey(Box<RegisteredDeviceKey>),
    /// The `device-key-metadata` kind.
    #[serde(rename = "device-key-metadata")]
    DeviceKeyMetadata(Box<DeviceKeyMetadataImported>),
    /// The `device-keys` kind.
    #[serde(rename = "device-keys")]
    DeviceKeys(Box<DeviceKeyListing>),
    /// The `doctor` kind.
    #[serde(rename = "doctor")]
    Doctor(Box<DoctorReport>),
    /// The `ended` kind.
    #[serde(rename = "ended")]
    Ended(Box<Ended>),
    /// The `error` kind.
    #[serde(rename = "error")]
    Error(Box<Problem>),
    /// The `forms` kind.
    #[serde(rename = "forms")]
    Forms(Box<FormsReport>),
    /// The `front-door` kind.
    #[serde(rename = "front-door")]
    FrontDoor(Box<FrontDoorReport>),
    /// The `glossary` kind.
    #[serde(rename = "glossary")]
    Glossary(Box<Vocabulary>),
    /// The `grant` kind.
    #[serde(rename = "grant")]
    Grant(Box<GrantReport>),
    /// The `guide` kind.
    #[serde(rename = "guide")]
    Guide(Box<GuideReport>),
    /// The `handoff` kind.
    #[serde(rename = "handoff")]
    Handoff(Box<HandoffReport>),
    /// The `held` kind.
    #[serde(rename = "held")]
    Held(Box<HeldReport>),
    /// The `history` kind.
    #[serde(rename = "history")]
    History(Box<HistoryReport>),
    /// The `hosting` kind.
    #[serde(rename = "hosting")]
    Hosting(Box<HostingReport>),
    /// The `household` kind.
    #[serde(rename = "household")]
    Household(Box<HouseholdReport>),
    /// The `import` kind.
    #[serde(rename = "import")]
    Import(Box<ImportReport>),
    /// The `in-flight` kind.
    #[serde(rename = "in-flight")]
    InFlight(Box<InFlightReport>),
    /// The `invitation` kind.
    #[serde(rename = "invitation")]
    Invitation(Box<Invitation>),
    /// The `job` kind.
    #[serde(rename = "job")]
    Job(Box<Started>),
    /// The `key-claim` kind.
    #[serde(rename = "key-claim")]
    KeyClaim(Box<KeyClaim>),
    /// The `keys` kind.
    #[serde(rename = "keys")]
    Keys(Box<KeyListing>),
    /// The `lifecycle` kind.
    #[serde(rename = "lifecycle")]
    Lifecycle(Box<LifecycleReport>),
    /// The `log` kind.
    #[serde(rename = "log")]
    Log(Box<LogLine>),
    /// The `logs` kind.
    #[serde(rename = "logs")]
    Logs(Box<LogsReport>),
    /// The `logs-exported` kind.
    #[serde(rename = "logs-exported")]
    LogsExported(Box<LogsExported>),
    /// The `metrics` kind.
    #[serde(rename = "metrics")]
    Metrics(Box<MetricsReport>),
    /// The `metrics-dashboard` kind.
    #[serde(rename = "metrics-dashboard")]
    MetricsDashboard(Box<MetricsDashboard>),
    /// The `migration` kind.
    #[serde(rename = "migration")]
    Migration(Box<MigrationReport>),
    /// The `minted-key` kind.
    #[serde(rename = "minted-key")]
    MintedKey(Box<MintedKey>),
    /// The `music` kind.
    #[serde(rename = "music")]
    Music(Box<MusicReport>),
    /// The `news` kind.
    #[serde(rename = "news")]
    News(Box<Newest>),
    /// The `news-items` kind.
    #[serde(rename = "news-items")]
    NewsItems(Box<News>),
    /// The `notify` kind.
    #[serde(rename = "notify")]
    Notify(Box<NotifyReport>),
    /// The `notify-heard` kind.
    #[serde(rename = "notify-heard")]
    NotifyHeard(Box<Heard>),
    /// The `notify-mine` kind.
    #[serde(rename = "notify-mine")]
    NotifyMine(Box<NotifyMineReport>),
    /// The `outbound` kind.
    #[serde(rename = "outbound")]
    Outbound(Box<Leaving>),
    /// The `pairing` kind.
    #[serde(rename = "pairing")]
    Pairing(Box<Pairing>),
    /// The `part-way` kind.
    #[serde(rename = "part-way")]
    PartWay(Box<PartWayReport>),
    /// The `password` kind.
    #[serde(rename = "password")]
    Password(Box<PasswordReport>),
    /// The `pausing` kind.
    #[serde(rename = "pausing")]
    Pausing(Box<PausingReport>),
    /// The `play` kind.
    #[serde(rename = "play")]
    Play(Box<PlayReport>),
    /// The `playback-stats` kind.
    #[serde(rename = "playback-stats")]
    PlaybackStats(Box<PlaybackStatsReport>),
    /// The `playing` kind.
    #[serde(rename = "playing")]
    Playing(Box<PlayingReport>),
    /// The `plugin-catalogue` kind.
    #[serde(rename = "plugin-catalogue")]
    PluginCatalogue(Box<PluginCatalogueReport>),
    /// The `plugin-claims` kind.
    #[serde(rename = "plugin-claims")]
    PluginClaims(Box<Claimed>),
    /// The `plugin-conformance` kind.
    #[serde(rename = "plugin-conformance")]
    PluginConformance(Box<Conformed>),
    /// The `plugin-provenance` kind.
    #[serde(rename = "plugin-provenance")]
    PluginProvenance(Box<Vouched>),
    /// The `plugin-recording` kind.
    #[serde(rename = "plugin-recording")]
    PluginRecording(Box<Recorded>),
    /// The `plugins` kind.
    #[serde(rename = "plugins")]
    Plugins(Box<PluginInstalls>),
    /// The `preview` kind.
    #[serde(rename = "preview")]
    Preview(Box<Plan>),
    /// The `provenance` kind.
    #[serde(rename = "provenance")]
    Provenance(Box<ProvenanceReport>),
    /// The `pull` kind.
    #[serde(rename = "pull")]
    Pull(Box<String>),
    /// The `push-endpoint` kind.
    #[serde(rename = "push-endpoint")]
    PushEndpoint(Box<RegisteredPushEndpoint>),
    /// The `push-endpoints` kind.
    #[serde(rename = "push-endpoints")]
    PushEndpoints(Box<PushEndpointListing>),
    /// The `push-key` kind.
    #[serde(rename = "push-key")]
    PushKey(Box<PushKey>),
    /// The `quality` kind.
    #[serde(rename = "quality")]
    Quality(Box<QualityReport>),
    /// The `queue` kind.
    #[serde(rename = "queue")]
    Queue(Box<QueueHealth>),
    /// The `ran` kind.
    #[serde(rename = "ran")]
    Ran(Box<RunReport>),
    /// The `removal` kind.
    #[serde(rename = "removal")]
    Removal(Box<HouseholdRemoval>),
    /// The `renewed` kind.
    #[serde(rename = "renewed")]
    Renewed(Box<Renewed>),
    /// The `repair` kind.
    #[serde(rename = "repair")]
    Repair(Box<RepairReport>),
    /// The `replacement` kind.
    #[serde(rename = "replacement")]
    Replacement(Box<ReplaceReport>),
    /// The `replay` kind.
    #[serde(rename = "replay")]
    Replay(Box<Replay>),
    /// The `reset` kind.
    #[serde(rename = "reset")]
    Reset(Box<ResetReport>),
    /// The `restore` kind.
    #[serde(rename = "restore")]
    Restore(Box<Restoration>),
    /// The `seed` kind.
    #[serde(rename = "seed")]
    Seed(Box<SeedReport>),
    /// The `self-update` kind.
    #[serde(rename = "self-update")]
    SelfUpdate(Box<UpdateReport>),
    /// The `served` kind.
    #[serde(rename = "served")]
    Served(Box<ServedReport>),
    /// The `settings` kind.
    #[serde(rename = "settings")]
    Settings(Box<SettingsReport>),
    /// The `settled` kind.
    #[serde(rename = "settled")]
    Settled(Box<SettledReport>),
    /// The `setup` kind.
    #[serde(rename = "setup")]
    Setup(Box<SetupReport>),
    /// The `sign-in-code` kind.
    #[serde(rename = "sign-in-code")]
    SignInCode(Box<SignInCode>),
    /// The `signed-out` kind.
    #[serde(rename = "signed-out")]
    SignedOut(Box<SignedOut>),
    /// The `space` kind.
    #[serde(rename = "space")]
    Space(Box<Reckoning>),
    /// The `stack` kind.
    #[serde(rename = "stack")]
    Stack(Box<StackReport>),
    /// The `standing` kind.
    #[serde(rename = "standing")]
    Standing(Box<StackStanding>),
    /// The `start` kind.
    #[serde(rename = "start")]
    Start(Box<String>),
    /// The `status` kind.
    #[serde(rename = "status")]
    Status(Box<StatusReport>),
    /// The `step` kind.
    #[serde(rename = "step")]
    Step(Box<Line>),
    /// The `stop-seeding` kind.
    #[serde(rename = "stop-seeding")]
    StopSeeding(Box<Letting>),
    /// The `stored` kind.
    #[serde(rename = "stored")]
    Stored(Box<Stored>),
    /// The `stuck` kind.
    #[serde(rename = "stuck")]
    Stuck(Box<StuckReport>),
    /// The `substitution` kind.
    #[serde(rename = "substitution")]
    Substitution(Box<SubstitutionReport>),
    /// The `subtitle-flag` kind.
    #[serde(rename = "subtitle-flag")]
    SubtitleFlag(Box<SubtitleFlagReport>),
    /// The `subtitle-languages` kind.
    #[serde(rename = "subtitle-languages")]
    SubtitleLanguages(Box<SubtitleLanguagesReport>),
    /// The `subtitles` kind.
    #[serde(rename = "subtitles")]
    Subtitles(Box<SubtitlesReport>),
    /// The `title` kind.
    #[serde(rename = "title")]
    Title(Box<TitleReport>),
    /// The `trace` kind.
    #[serde(rename = "trace")]
    Trace(Box<TraceReport>),
    /// The `tuned` kind.
    #[serde(rename = "tuned")]
    Tuned(Box<TunedReport>),
    /// The `undo` kind.
    #[serde(rename = "undo")]
    Undo(Box<UndoReversal>),
    /// The `uninstall` kind.
    #[serde(rename = "uninstall")]
    Uninstall(Box<Uninstall>),
    /// The `untuned` kind.
    #[serde(rename = "untuned")]
    Untuned(Box<Untuned>),
    /// The `update` kind.
    #[serde(rename = "update")]
    Update(Box<StackUpdateReport>),
    /// The `upgrade` kind.
    #[serde(rename = "upgrade")]
    Upgrade(Box<UpgradeReport>),
    /// The `upkeep` kind.
    #[serde(rename = "upkeep")]
    Upkeep(Box<UpkeepReport>),
    /// The `version` kind.
    #[serde(rename = "version")]
    Version(Box<VersionReport>),
    /// The `viewing-history` kind.
    #[serde(rename = "viewing-history")]
    ViewingHistory(Box<ViewingHistoryReport>),
    /// The `wake` kind.
    #[serde(rename = "wake")]
    Wake(Box<WakeReport>),
    /// The `walkthrough` kind.
    #[serde(rename = "walkthrough")]
    Walkthrough(Box<WalkthroughReport>),
    /// The `walkthrough-offer` kind.
    #[serde(rename = "walkthrough-offer")]
    WalkthroughOffer(Box<Why>),
    /// The `watch` kind.
    #[serde(rename = "watch")]
    Watch(Box<SupervisionReport>),
    /// The `watched` kind.
    #[serde(rename = "watched")]
    Watched(Box<WatchedReport>),
    /// The `watcher` kind.
    #[serde(rename = "watcher")]
    Watcher(Box<WatcherReport>),
    /// The `wiring` kind.
    #[serde(rename = "wiring")]
    Wiring(Box<WiringReport>),
    /// The `wizard` kind.
    #[serde(rename = "wizard")]
    Wizard(Box<WizardReport>),
    /// The `word` kind.
    #[serde(rename = "word")]
    Word(Box<Term>),
}
