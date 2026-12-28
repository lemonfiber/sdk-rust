/// The network a service runs inside instead of its own, its filler's, a fence's or the
/// egress guard's it fronts, or the sibling it carries out of the machine.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceNetwork {
    /// The service of its own plugin it carries out of the machine, holding nothing, where
    /// it is that service's egress.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egress_for: Option<String>,
    /// Whether it fetches whatever address it is handed, and so runs inside a fence that
    /// refuses every private address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fenced: Option<bool>,
    /// Whether it runs inside the network of the egress guard it fronts, with none of its
    /// own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fronted: Option<bool>,
    /// Whether it is held inside the stack, behind a fence passing only what is inside its
    /// own networks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub internal: Option<bool>,
    /// The capability whose filler's network it runs inside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

/// How tightly the container is held.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ServicePosture {
    /// Six kernel capabilities, no privilege gained, a bounded process count.
    #[serde(rename = "standard")]
    Standard,
    /// A read-only root and no kernel capability at all, besides.
    #[serde(rename = "confined")]
    Confined,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Where one service comes from, as the stack declares it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceProvenance {
    /// The digest of the image that runs, where the stack names one.
    ///
    /// Beside the tag rather than instead of it: the tag is the version somebody reads,
    /// and the digest is the one image that version was when it was pinned, which is
    /// what is pulled and what somebody verifies against the registry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<String>,
    /// The service's id, which is also its Compose service name.
    pub id: String,
    /// The image it runs, without a tag.
    pub image: String,
    /// The SPDX identifier of the licence it is published under.
    ///
    /// Stated rather than summarised as *open source*, because the identifier is what
    /// somebody checks against the project — and because the four in this stack are
    /// not interchangeable to anybody deciding what to do with what they run.
    pub license: String,
    /// What it is called in front of an operator.
    pub name: String,
    /// The exact tag this stack pins it at.
    ///
    /// Kept apart from the image rather than written as one reference, so that a
    /// caller comparing what is pinned against what a project has released is
    /// comparing versions rather than parsing them out of a string. The two are
    /// printed together for a person, because a version without the image it belongs
    /// to names nothing that can be fetched.
    pub pinned: String,
    /// The project it is built from.
    ///
    /// The whole point of the entry for anybody verifying: the licence is a string
    /// this stack wrote down, and this is where somebody goes to find out whether the
    /// project still agrees with it.
    pub upstream: String,
}

/// A further port a service publishes on its tier.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServicePublish {
    /// Where it answers inside the container, `port` where absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listens: Option<u16>,
    /// Where it is published on the host.
    pub port: u16,
}

/// A sibling of an adapter's plugin standing in as its upstream's rehearsal instance, and
/// where the adapter finds its whole configuration directory.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceRehearsal {
    /// The absolute path inside the adapter its configuration directory lands at.
    pub at: String,
    /// The sibling service, by id.
    pub service: String,
}

/// A secret the manifest declares.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceSecretOf {
    /// The declared secret's name.
    pub secret: String,
    /// The URL the secret is written into, at the one `{secret}` in its user or password,
    /// where the service reads it only inside a URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub within: Option<String>,
}

/// An operator setting, with what is written while none is recorded.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceSetting {
    /// What is written while the operator has recorded no value.
    pub default: super::ServiceConstant,
    /// What the setting is for, in the operator's words, where this reference says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The values of other settings under which it is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<std::collections::BTreeMap<String, Vec<super::ServiceConstant>>>,
    /// The values its service accepts, where it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub one_of: Option<Vec<super::SettingChoice>>,
    /// Whether the variable holds the addresses its service answers at, which lemonfiber
    /// fills in with those the household reaches it at, the operator's value beside them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reached_at: Option<bool>,
    /// What a recording gives the service in the operator's place, where only the
    /// operator holds the value and the service needs one to start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_with: Option<super::RecordedWith>,
    /// The setting's name.
    pub setting: String,
    /// The variable an earlier release kept its value under in the stack's environment
    /// file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
}

/// What one service is actually doing.
///
/// Ordered from worst to best, so a form's condition is the minimum across its
/// services and needs no comparison table. The declaration order is therefore
/// load-bearing.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ServiceState {
    /// Exited without being asked to, and is not coming back on its own.
    #[serde(rename = "failed")]
    Failed,
    /// Exiting and restarting repeatedly.
    #[serde(rename = "crash-looping")]
    CrashLooping,
    /// Running, and its own probe says it is not working.
    #[serde(rename = "unhealthy")]
    Unhealthy,
    /// No container exists.
    #[serde(rename = "absent")]
    Absent,
    /// A container exists and is not running.
    #[serde(rename = "stopped")]
    Stopped,
    /// Running, and still inside its probe's start period.
    #[serde(rename = "starting")]
    Starting,
    /// Running, and declaring no probe by which to know more.
    ///
    /// Distinct from healthy on purpose. A service that cannot be asked is not
    /// a service that answered, and rendering the two identically is how a
    /// dashboard comes to be believed about something it never checked.
    #[serde(rename = "running")]
    Running,
    /// Running and passing its own probe.
    #[serde(rename = "healthy")]
    Healthy,
    /// The operating system owns this one, not lemonfiber.
    #[serde(rename = "host-managed")]
    HostManaged,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The address of a capability's filler.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceUrlOf {
    /// The medium the filler asked for files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<String>,
    /// The upstream's own API, where the ask reaches the upstream an adapter fronts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<String>,
    /// The capability asked for.
    pub url_of: String,
}

/// The user and group the stack's services run as.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ServiceUser {
    /// Where the two come from.
    pub from: super::UserFrom,
    /// The group id.
    pub gid: u32,
    /// The user id.
    pub uid: u32,
}

/// A user mode a manifest writes by name.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ServiceUserMode {
    /// No user: the image decides.
    #[serde(rename = "image")]
    Image,
    /// `PUID` and `PGID` set to the operator's.
    #[serde(rename = "puid-env")]
    PuidEnv,
    /// The operator's uid and gid as the container's user.
    #[serde(rename = "uid")]
    Uid,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// How a manifest writes [`UserMode`]: a mode by name, or the variables an image reads
/// the operator's ids from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ServiceUserModeWritten {
    /// A mode by name.
    ServiceUserMode(Box<super::ServiceUserMode>),
    /// The variables its image reads the operator's uid and gid from.
    ServiceIdVariables(Box<super::ServiceIdVariables>),
    /// A value this client was not generated with, as it arrived.
    Unrecognised(serde_json::Value),
}

/// One environment variable's value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ServiceValue {
    /// A constant.
    ServiceConstant(Box<super::ServiceConstant>),
    /// An operator setting.
    ServiceSetting(Box<super::ServiceSetting>),
    /// A capability's filler's address.
    ServiceUrlOf(Box<super::ServiceUrlOf>),
    /// A declared secret.
    ServiceSecretOf(Box<super::ServiceSecretOf>),
    /// A value this client was not generated with, as it arrived.
    Unrecognised(serde_json::Value),
}

/// What a caller offers at the door.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionBody {
    /// The claim token an invitation's join link carries, where this is a claim.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
    /// Who they say they are, where they say so. Absent from an operator signing in
    /// with the machine's own password, which is nobody's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// What was typed: at a claim, the password they chose.
    pub password: String,
}

impl std::fmt::Debug for SessionBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SessionBody")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// What a caller sends to the door: nothing to ask for a code, the handle to finish one.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SessionCodeBody {
    /// The handle a code was answered with, where this finishes signing in by it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<String>,
}

impl std::fmt::Debug for SessionCodeBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SessionCodeBody")
            .finish_non_exhaustive()
    }
}

/// Whether this stack is set up.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SetUp {
    /// Nothing is configured and no setup has begun.
    #[serde(rename = "none")]
    None,
    /// A setup has begun and not finished: answers are being gathered, are waiting for
    /// review, or an apply stopped part-way.
    #[serde(rename = "part-way")]
    PartWay,
    /// The stack is configured and no setup is part-way through.
    #[serde(rename = "done")]
    Done,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A change to one or more settings, made in one act.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingChange {
    /// What this reading names itself, part by part.
    pub agreement: String,
    /// Whether it was written.
    pub applied: bool,
    /// Each claim the first start of a service it starts asked, as a seed reports one: a
    /// part somebody else holds reads as refused and was left running. On a rehearsal, each
    /// claim it would ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claimed: Option<Vec<super::Wiring>>,
    /// Every service held back that the change releases while no running form holds it,
    /// which the next start of a form holding it starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred: Option<Vec<String>>,
    /// Each proof owed a service it starts, with what asking it came to.
    pub proved: Vec<super::PluginProving>,
    /// Every service whose entry the change regenerates.
    pub regenerates: Vec<String>,
    /// Every running service the change restarts.
    pub restarts: Vec<String>,
    /// Each setting the act moves, in name order.
    pub settings: Vec<super::SettingMove>,
    /// Every service held back that the change starts, having given the last thing it
    /// waited for.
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
    /// Why the services it restarts were not restarted, where they were not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrestarted: Option<String>,
    /// Every service it started that a proof owed it did not hold for and that could not
    /// be stopped again, each with why.
    pub unstopped: Vec<super::Unstopped>,
    /// The services held back once the change is made, each with what it waits for.
    pub waiting: Vec<super::Waiting>,
}

/// One value a setting accepts.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum SettingChoice {
    /// A value that is always a choice.
    ServiceConstant(Box<super::ServiceConstant>),
    /// Values that are choices only where `needs` is met.
    SettingChoiceNeeding(Box<super::SettingChoiceNeeding>),
    /// One value that says what it is for.
    SettingChoiceDescribed(Box<super::SettingChoiceDescribed>),
    /// A value this client was not generated with, as it arrived.
    Unrecognised(serde_json::Value),
}

/// One value that says what it is for, a choice only where `needs` is met where it names
/// any setting.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingChoiceDescribed {
    /// What choosing it means, in the operator's words.
    pub description: String,
    /// What it is a choice under; nothing where it always is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs: Option<std::collections::BTreeMap<String, Vec<super::ServiceConstant>>>,
    /// The value.
    pub value: super::ServiceConstant,
}

/// Values that are choices only where the other settings `needs` names hold one of the
/// values it lists.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingChoiceNeeding {
    /// What they are choices under.
    pub needs: std::collections::BTreeMap<String, Vec<super::ServiceConstant>>,
    /// The values.
    pub values: Vec<super::ServiceConstant>,
}

/// What a setting falls back to while it holds no operator value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "of")]
#[non_exhaustive]
pub enum SettingDefault {
    /// One of the core's own settings, with what the core reads while none is recorded.
    #[serde(rename = "core")]
    Core {
        /// The value.
        value: String,
    },
    /// The one default every reader whose `needs` are met declares. Empty is empty by
    /// default.
    #[serde(rename = "declared")]
    Declared {
        /// The value.
        value: String,
    },
    /// Each reader's own, where the readers whose `needs` are met declare different ones.
    #[serde(rename = "per-reader")]
    PerReader {
        /// Every reader, those whose `needs` are unmet included.
        readers: Vec<super::ReaderDefault>,
    },
    /// Nothing declares one, so nothing is written for it.
    #[serde(rename = "none")]
    None,
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<SettingDefault, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for SettingDefault {
    const TAG: Option<&str> = Some("of");
    const KNOWN: &[&str] = &["core", "declared", "per-reader", "none"];
}

/// One setting a change moves.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingMove {
    /// What moving it costs, where it costs anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consequence: Option<String>,
    /// What it falls back to while it holds no operator value, read with the change in
    /// place.
    pub default: super::SettingDefault,
    /// The setting.
    pub setting: String,
    /// What it is to hold, or nothing where it is cleared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// What it holds now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
}

/// One setting.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingRead {
    /// Every value it accepts, where its manifest declares them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<super::Choosable>>,
    /// What the core reads while no value is recorded, for one of the core's own settings
    /// that holds anything then; a service's setting has its manifest's on each reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// What it is for, where its manifest, or the core for one of its own, says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The environment file's key it is held under, where it is held there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
    /// Its name.
    pub name: String,
    /// What the value recorded has its readers do, where that is worth saying: answer at any
    /// address, or leave out an entry they cannot read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Each service that reads it.
    pub readers: Vec<super::Reader>,
    /// The operator's value, where one is recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Whose it is.
    pub whose: super::Owner,
}

/// One setting, as it is safe to show.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingReport {
    /// The setting's name.
    pub key: String,
    /// Where the value came from, beside the value rather than behind a second
    /// request — reading a setting and reading what put it there are one act.
    pub origin: super::ValueOrigin,
    /// Whether the value was withheld.
    pub secret: bool,
    /// Its value, or a note that it is set and withheld.
    pub value: String,
}

/// The action a setting is written with.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SettingWrite {
    /// `config-set`, which writes the configuration.
    #[serde(rename = "config-set")]
    ConfigSet,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Every setting and secret the stack's services read, and what changing a setting came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettingsReport {
    /// The change asked for, where one was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<super::SettingChange>,
    /// The secret the operator entered, where this answers one entered, never with its
    /// value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entered: Option<super::SecretEntered>,
    /// Each of lemonfiber's own guards this act moved onto its plugin after its own
    /// change, or on a reading would move, for good and with no yes of its own; one it
    /// could not move stays on offer and says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<Vec<super::StackMoveTaken>>,
    /// Whether this was a rehearsal.
    pub rehearsed: bool,
    /// Every secret a service's environment names, in name order, never with its value.
    pub secrets: Vec<super::SecretRead>,
    /// Every setting, in name order.
    pub settings: Vec<super::SettingRead>,
    /// The operator's overlay and every service it changes, where there is one: merged
    /// over the project this run would start, and held to nothing lemonfiber vets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unvetted: Option<super::Unvetted>,
    /// The services held back until the operator gives what they need to start, each
    /// with what it waits for, as status names them.
    pub waiting: Vec<super::Waiting>,
}

/// What became of a rotation.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "settled")]
#[non_exhaustive]
pub enum Settled {
    /// The replacement was proven and is now the value in force.
    #[serde(rename = "replaced")]
    Replaced {
        /// What the service did while proving it — an observation, never the value.
        observed: String,
    },
    /// The service answered and refused the replacement. Nothing was changed.
    #[serde(rename = "refused")]
    Refused {
        /// What the service said, with any credential in it withheld.
        detail: String,
    },
    /// Nothing usable answered, so the replacement could not be proven. Nothing
    /// was changed, because an unproven replacement is not a better one.
    #[serde(rename = "unproven")]
    Unproven {
        /// Why nothing could be concluded.
        detail: String,
    },
    /// The replacement is in force, and did not reach everything that reads it: the
    /// service replaced the credential itself and the replacement did not answer, or a
    /// file that names it could not be written.
    ///
    /// The one way of not landing that keeps nothing: a service asked to replace its
    /// own key drops the old one the moment it makes the new one, and a value already
    /// held cannot be called replaced while a copy of it was never written. What is owed
    /// is the command that hands the new one out.
    #[serde(rename = "replaced-unproven")]
    ReplacedUnproven {
        /// What did not answer, and what to run once it does.
        detail: String,
    },
    /// Nothing was attempted, because this run only said what a rotation would do.
    ///
    /// Its own outcome rather than one of the refusals above, because it is not a
    /// refusal: nothing went wrong, and what an operator is being told is what would
    /// happen if they ran it again meaning it. Carrying its own three fields rather
    /// than one sentence, because "it would rotate the administrator's password" is not a
    /// report — where the value lives is what would be written over, and what is owed
    /// afterwards is the half nobody finds out about until a consumer stops working.
    ///
    /// No value appears here and none is generated to put here. A replacement minted
    /// to describe a rotation is a secret that exists because somebody asked a
    /// question, and it would then have to be kept or thrown away — and one thrown
    /// away may be one the service has already taken.
    #[serde(rename = "rehearsed")]
    Rehearsed {
        /// What would still need doing before every consumer held the replacement.
        afterwards: Vec<String>,
        /// What a real run would do, step by step, in lemonfiber's own words.
        detail: String,
        /// Where the value that would be replaced is kept.
        location: String,
    },
    /// Nothing in this stack holds a credential by that name.
    #[serde(rename = "unknown")]
    Unknown {
        /// The names that would have been accepted.
        known: Vec<String>,
    },
    /// A replacement for this one does not come from here.
    ///
    /// Either the operator's provider issued it, in which case inventing one would
    /// produce a credential no service has ever heard of; or the service that holds
    /// it offers no way to change it in place. Either way what is owed is a
    /// sentence saying where a replacement does come from, not an attempt.
    #[serde(rename = "elsewhere")]
    Elsewhere {
        /// Where a replacement comes from, and what to do once it exists.
        detail: String,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged, deserialize_with = "crate::open::unrecognised::<Settled, _>")]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for Settled {
    const TAG: Option<&str> = Some("settled");
    const KNOWN: &[&str] = &[
        "replaced",
        "refused",
        "unproven",
        "replaced-unproven",
        "rehearsed",
        "unknown",
        "elsewhere",
    ];
}

/// What setup settled, read from the configuration as it stands, and whether this stack
/// is set up.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SettledReport {
    /// Where the library is kept, a path on this machine or an NFS export as `DATA_ROOT`
    /// names it, or nothing where no data root is configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_root: Option<String>,
    /// Which ways of downloading are configured.
    pub protocols: super::Protocols,
    /// The user and group the stack's services run as.
    pub service_user: super::ServiceUser,
    /// Whether this stack is set up.
    pub setup: super::SetUp,
}

/// One answer, tagged by the step it belongs to.
///
/// Read back as well as built, because a surface that is not in this process
/// submits one: the tag is the step, so an answer names the question it belongs
/// to rather than arriving as a field a reader has to guess the meaning of.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SetupAnswerBody {
    /// The house's zone and locale, as the operator confirmed or gave them.
    #[serde(rename = "house")]
    House(Box<super::SetupHouse>),
    /// The protocol choice.
    #[serde(rename = "protocols")]
    Protocols(Box<super::Protocols>),
    /// Whether a VPN carries the torrents, and where none does, that the operator
    /// accepted what that means.
    #[serde(rename = "vpn")]
    Vpn(Box<super::SetupVpn>),
    /// The data location.
    #[serde(rename = "data-location")]
    DataLocation(String),
    /// The indexer credential the operator settled on, or none where they entered
    /// nothing.
    #[serde(rename = "credentials")]
    Credentials(Option<super::Indexer>),
    /// Whether the indexer serves Usenet or torrents.
    #[serde(rename = "indexer-protocol")]
    IndexerProtocol(Box<super::IndexerProtocol>),
    /// The Usenet provider the operator settled on, or none where they entered
    /// nothing.
    #[serde(rename = "provider")]
    Provider(Option<super::Provider>),
    /// The container user and group, or none where it is not needed.
    #[serde(rename = "service-user")]
    ServiceUser(Option<(u32, u32)>),
    /// How the library is served.
    #[serde(rename = "library")]
    Library(Box<super::Library>),
    /// How much the operator wants to be told about.
    #[serde(rename = "notifications")]
    Notifications(Box<super::Appetite>),
    /// Whether the household uses it.
    #[serde(rename = "household")]
    Household(bool),
    /// Whether to start on boot.
    #[serde(rename = "autostart")]
    Autostart(bool),
}

/// The egress guard's settings and secrets, as setup's VPN step was answered with them.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SetupGuarded {
    /// Each of its secrets given, by the name the secret store holds it under, with its
    /// value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secrets: Option<std::collections::BTreeMap<String, String>>,
    /// Each of its settings given, by name, with its value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<std::collections::BTreeMap<String, String>>,
}

impl std::fmt::Debug for SetupGuarded {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetupGuarded")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

/// Where the house is: the zone the stack runs in and the house's language and region.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SetupHouse {
    /// The house's language and region.
    pub locale: super::Locale,
    /// The zone the stack runs in, which it writes as `TZ`.
    pub zone: super::Zone,
}

/// How a setup run ended.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum SetupOutcome {
    /// The reviewed answers were written.
    #[serde(rename = "applied")]
    Applied,
    /// The plan was seen and not applied; nothing was written.
    #[serde(rename = "abandoned")]
    Abandoned,
    /// Nothing was asked, because this machine was already set up.
    #[serde(rename = "already-set-up")]
    AlreadySetUp,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// The way out of an interrupted apply a caller picked.
///
/// A named field rather than a bare word, so the body is an object like every other
/// this surface takes and a second thing to decide can be added without the shape
/// changing under a caller.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SetupRecoverBody {
    /// Which of the three ways out.
    pub choice: super::Choice,
}

/// What a setup run came to, and what it settled on.
///
/// **Deliberately not the settings themselves.** Setup writes an indexer key and a
/// service password among them, and a report a script can read is a report a script
/// can log — into a file, a CI transcript, somebody's terminal history. So this says
/// what was *decided* and never what was *entered*, and the fields are chosen one at
/// a time rather than by serialising a struct that might later gain a secret.
///
/// The indexer's address is left out for that reason rather than because it is
/// itself a secret: it is entered beside its key, and the two travel together in
/// every place an operator copies them from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SetupReport {
    /// Where the library was put, where a location was chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_root: Option<String>,
    /// How the run ended.
    pub outcome: super::SetupOutcome,
    /// Which ways of downloading the stack was set up for.
    pub protocols: super::Protocols,
    /// The user the services run as, as `uid:gid`, where one was set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_user: Option<String>,
}

/// Whether a VPN carries the torrent traffic, and where none does, that the
/// operator was told what that costs and chose to go on.
///
/// Two states rather than a bool, because the second is not merely "no". Torrents
/// expose the home address to every peer, so going without is a decision the
/// operator has to make knowingly — and one a later run must not quietly re-ask,
/// nor a diagnosis mistake for an oversight. Recording the acceptance is what
/// makes it theirs.
///
/// Read from what a progress file written before the egress guard's questions holds
/// too: the bare `"carrying"` reads as carrying with nothing given.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum SetupVpn {
    /// Carrying, with what was given.
    SetupVpnCarrying(Box<super::SetupVpnCarrying>),
    /// Carrying with nothing given, or nothing carrying it.
    SetupVpnSaid(Box<super::SetupVpnSaid>),
}

/// Carrying, with what was given.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SetupVpnCarrying {
    /// A VPN carries it, through the egress guard set up with what was given.
    #[serde(rename = "carrying")]
    Carrying(Box<super::SetupGuarded>),
}

/// Either answer, in a word.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SetupVpnSaid {
    /// A VPN carries it, with nothing given for the egress guard.
    #[serde(rename = "carrying")]
    Carrying,
    /// Nothing does, and the operator confirmed they understood that.
    #[serde(rename = "absent")]
    Absent,
}

/// Which walkthrough this stack is offered.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Shape {
    /// The full walk: search, grab, download, import, and see it in the library.
    #[serde(rename = "pipeline")]
    Pipeline,
    /// The walk for a stack that acquires nothing: point at media already on disk and
    /// confirm the media server can see it.
    #[serde(rename = "library-only")]
    LibraryOnly,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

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
