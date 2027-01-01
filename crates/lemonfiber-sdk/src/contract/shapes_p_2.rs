/// One capability a placed service asks for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginAsking {
    /// The core capability asked for.
    pub capability: String,
    /// Whether every service that fills it is reached rather than one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each: Option<bool>,
    /// The medium the filler it reaches files, where it narrows the ask to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<String>,
    /// The media it asks a filler of, where it narrows the ask to the fillers of those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_types: Option<Vec<String>>,
    /// The upstream's own API it talks in, or every API it talks in any of, which it
    /// reaches in place of the adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<super::Apis>,
}

/// The upstream image a service's image is built on, and the release of it the build
/// started from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginBuiltOn {
    /// The upstream image's registry path as the build names it, without tag or digest.
    pub image: String,
    /// The upstream's release the build started from, as that image tags it.
    pub release: String,
}

/// What the catalogue offers, or why it was not read.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginCatalogueReport {
    /// Every plugin the verified index offers, by id; empty where it was not read.
    pub entries: Vec<super::CataloguedPlugin>,
    /// Why the index could not be read. Present where it failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failure: Option<super::CatalogueFailure>,
    /// When the index listed was published. Present where it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<super::Instant>,
    /// Which release of the catalogue the index listed is. Present where it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serial: Option<u64>,
    /// The setting that keeps the catalogue from being asked, and how to let it be.
    /// Present where it is switched off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setting: Option<super::ReachSetting>,
    /// Whether the catalogue was read, switched off, or could not be read.
    pub state: super::PluginCatalogueState,
    /// How many entries the index holds that could not be listed, for lacking a fact an
    /// entry carries. Present where it was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<u64>,
}

/// Whether the catalogue was read.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PluginCatalogueState {
    /// Its index was fetched and verified.
    #[serde(rename = "listed")]
    Listed,
    /// Reaching it is switched off, and nothing was asked of it.
    #[serde(rename = "off")]
    Off,
    /// Its index or signature could not be fetched, verified or read.
    #[serde(rename = "failed")]
    Failed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One change installing a plugin makes to the machine.
///
/// A path and what goes at it, which is the whole of what an install touches. None is an
/// edit to a file the stack already has: a plugin's route is the proxy's routing table
/// and its dashboard entry the panel list's, each applied over its contract.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginChange {
    /// Where it lands, in full.
    ///
    /// In full rather than relative to the stack, because *what is this about to do
    /// to my machine* is answered by a path somebody can go and look at — and a
    /// relative one is right about a directory the reader has to work out for
    /// themselves.
    pub path: String,
    /// Each placeholder the file as shipped names a secret by, in the order it holds them:
    /// none for anything but a starting file naming a secret, and never a value.
    pub placeholders: Vec<super::PluginPlaceholder>,
    /// What lands there.
    pub puts: super::PluginPuts,
}

/// One check that stands differently after an install than it did before.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginChangedCheck {
    /// How the same check read before the install, or nothing where it was not
    /// raised at all.
    ///
    /// Absent means the check produced no finding beforehand, which is read as it
    /// holding: a finding no longer raised is a fault no longer there, and the same
    /// rule read backwards is that one not yet raised was not yet a fault.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<super::DoctorVerdict>,
    /// The check as it reads now, with everything the diagnosis says about it.
    ///
    /// The finding itself rather than a summary of it, because what an operator does
    /// next is read the remedy, the service's own output and what else is causing it
    /// — and a second, thinner shape of the same fact is where those stop arriving.
    pub now: super::Finding,
}

/// A kind of constraint an expectation can put on a body.
///
/// The same vocabulary a proof's expectation and a contributed check's use, so that
/// "a status alone is not evidence" is one rule rather than three. Read as well as
/// written: a declaration that an assertion fails on a recording names the one of these
/// that fails there.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PluginConstraint {
    /// The status alone.
    #[serde(rename = "status")]
    Status,
    /// Keys carrying exactly these values.
    #[serde(rename = "json")]
    Json,
    /// Keys that must be present, whatever they hold.
    #[serde(rename = "json_has_keys")]
    JsonHasKeys,
    /// Keys that must hold a given kind of thing.
    #[serde(rename = "json_types")]
    JsonTypes,
    /// Keys that must hold at least a given number.
    #[serde(rename = "json_at_least")]
    JsonAtLeast,
    /// The answer read as an array, with at least a given number of entries.
    #[serde(rename = "json_array_min")]
    JsonArrayMin,
    /// The answer did not parse as JSON at all.
    #[serde(rename = "json_is_absent")]
    JsonIsAbsent,
    /// The content type it is served as.
    #[serde(rename = "content_type")]
    ContentType,
    /// What the body must begin with.
    #[serde(rename = "body_starts_with")]
    BodyStartsWith,
    /// The exit status a run ends with.
    #[serde(rename = "exit")]
    Exit,
    /// What a run's standard output begins with.
    #[serde(rename = "stdout_starts_with")]
    StdoutStartsWith,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What a plugin declared about itself, as its install read it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginDeclaration {
    /// Every capability it claims, core and its own, in the order it declares them.
    ///
    /// Apart from what its services fill: a claim is what it says it can do and has to
    /// demonstrate, and a capability of its own is claimed without anything asking for
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<Vec<String>>,
    /// The licence it is distributed under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    /// Every bundled setting it declares it may change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overrides: Option<Vec<super::PluginOverriding>>,
    /// Every destination a recipe of its could reach that is not one of its own
    /// services: a service of this stack's, or a name outside it.
    ///
    /// Recorded as declared rather than sorted into the two here, because which names
    /// are this stack's is a question about the stack, and the stack a record is read
    /// against is the one on the machine when it is read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reaches: Option<Vec<String>>,
    /// Whether anybody reviewed it before it was installed.
    ///
    /// True for a plugin installed by name through a catalogue index whose signature
    /// verified, and false for every install from a source an operator named. Carried
    /// rather than left implicit, because an unreviewed plugin is to be said to be one
    /// for as long as it is installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<bool>,
    /// Every credential it says it will hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Vec<super::PluginSecret>>,
    /// What refusing each of [`Self::reaches`] stops, in the same order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stops: Option<Vec<super::PluginStopping>>,
    /// Where its source is published, as the plugin names it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<String>,
}

/// The one verdict a declaration may name.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PluginDeclaredVerdict {
    /// The assertion fails on the recording, on the constraint the declaration names.
    #[serde(rename = "fails")]
    Fails,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What asking for one of an installed plugin's demand recipes came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginDemand {
    /// The plugin whose recipe it is.
    pub plugin: String,
    /// What running it came to, or nothing where it was only read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<super::PluginRecipeRan>,
    /// The recipe as the operator agrees to it: its calls, what it asks for, and every
    /// value it would carry where.
    pub recipe: super::PluginRecipe,
}

/// What the verdicts in a report were reached against.
///
/// One value, because one is all this build can produce: nothing here asks a service
/// anything. It is a field rather than a sentence for the reason a verdict is one — a
/// reader handed `demonstrated` has nothing else in the document to tell a recording
/// that answered from a service that did, and the weaker of those two claims must not
/// be readable as the stronger. The prose says it on the page; this says it to
/// whatever consumes the report: an author's own CI, a catalogue, anything counting
/// passes. Naming the axis now is what made the second kind of evidence a change the
/// compiler walked somebody through rather than one they had to remember.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum PluginEvidence {
    /// The recordings the plugin ships. No service was asked anything.
    #[serde(rename = "recordings")]
    Recordings,
    /// The service itself, running on this machine and asked.
    ///
    /// The stronger of the two and the one only an install can reach: an author has
    /// no instance to ask and the catalogue has none either, which is the whole
    /// reason recordings exist. A verdict reached here says the service did the
    /// thing on the machine it is installed on, and it must not be readable as the
    /// weaker claim any more than the weaker may be read as this.
    #[serde(rename = "service")]
    Service,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A recording an assertion fails on, the one constraint of its expectation that fails
/// there, and why.
///
/// For an assertion whose passing state nobody can record, such as a check that a server
/// has an owner where claiming one needs an account the plugin's CI does not hold: the
/// state it exists to find can be recorded, and the declaration says which constraint
/// tells the two states apart. It changes the verdict on that recording and on nothing
/// else — the live service and every other recording are held to the expectation as it
/// is written.
///
/// It names a constraint rather than only a recording, because a recording that began
/// failing for another reason — a truncated file, an error recorded by mistake — would
/// otherwise read as failing as declared, excusing a failure nobody had looked at.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginExpectedFailure {
    /// The key of the expectation that fails on the recording, and one it carries.
    pub constraint: super::PluginConstraint,
    /// The recording the assertion fails on. It may be the assertion's own `fixture`.
    pub fixture: String,
    /// Where within that constraint it fails, written exactly as the expectation writes
    /// it. Present for a key-wise constraint and absent for one about the whole answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Why this recording is one the assertion fails on. Reported with the verdict every
    /// time.
    pub reason: String,
    /// `fails`, and nothing else: passing is what the expectation already says, and
    /// could-not-run is never excused.
    pub verdict: super::PluginDeclaredVerdict,
}

/// One recording an assertion fails on as its manifest declares.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginFailingAsDeclared {
    /// The constraint of the expectation that fails there.
    pub constraint: super::PluginConstraint,
    /// The recording.
    pub fixture: String,
    /// What the recording held there.
    pub held: String,
    /// Where within that constraint, for one that looks at places.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// Why the manifest says this recording is one the assertion fails on.
    pub reason: String,
}

/// A credential the operator granted a third-party plugin, another service's or the
/// operator's own, named by the setting it is held under and never by its value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginGrant {
    /// The plugin's service whose ask a connection carries the credential for, or which
    /// fills the capability an operator's credential is handed for; absent on a grant a
    /// secret asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<String>,
    /// When the operator approved it, as the record stamps every change.
    /// Absent on an offer's account of a grant, which nobody has approved yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<super::Instant>,
    /// The setting the credential is held under, as the credentials read names it.
    pub credential: String,
    /// The capability of the plugin's own it was granted to fill, or on a grant an ask
    /// carries, the capability the plugin's service asks for.
    pub r#for: String,
    /// The service whose credential it is; absent on the operator's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// Whose credential it is: a service's, which `of` names, or the operator's own; a
    /// service's where it is not written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<super::GrantOwner>,
}

/// One credential that would cross to a plugin, as the reading states it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginGranting {
    /// What approving it, or declining it, is written as, apart from the offer.
    pub approval: String,
    /// The plugin's service whose ask a connection would carry it for, or which would fill
    /// the capability an operator's credential is handed for; absent on a grant a secret
    /// asks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<String>,
    /// The setting the credential is held under, as the credentials read names it.
    pub credential: String,
    /// The capability of the plugin's own it would be granted to fill, or the capability
    /// the plugin's service asks for.
    pub r#for: String,
    /// The service whose credential it is; absent on the operator's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// Whose credential it is: a service's, which `of` names, or the operator's own.
    pub owner: super::GrantOwner,
}

/// What an install came to, and what it took to get there.
///
/// **The three lists below are stated whether the run wrote anything or not, and that
/// is the whole of what makes a rehearsal worth running.** A rehearsal that reported
/// less than the real run would be a preview of a different operation; one that
/// reported it from code of its own would be a second derivation free to disagree
/// with the one that acts. So they are filled in one place, from the manifest and from
/// the very list of writes the install is carried out from, and the surface says them
/// in whichever tense `recorded` calls for.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginInstall {
    /// What those verdicts were reached against, or nothing where none were reached.
    ///
    /// Carried rather than assumed, because the two kinds of evidence are not the
    /// same claim: an author's read asks the recordings a plugin ships, and an
    /// install asks the service running on this machine. The weaker must not be
    /// readable as the stronger, and a reader handed a verdict has nothing else in
    /// the document to tell them apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub against: Option<super::PluginEvidence>,
    /// Every ask its services would make, each with what it would reach and how that
    /// would be settled.
    pub asks: Vec<super::Wired>,
    /// The forms it joins, where none of them was running once it was installed: its
    /// services were stopped then, and start with the first of these that is started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awaits: Option<Vec<String>>,
    /// Every change it makes to the machine, in the order it makes them.
    pub changes: Vec<super::PluginChange>,
    /// Every ask of the stack's the install leaves contested that is not contested
    /// now, as it would then stand.
    ///
    /// A plugin's service that claims what the stack asks for is a candidate like any
    /// other, so installing it leaves the ask refused until somebody chooses — which is
    /// a change to what the stack does, and stated with the rest before it happens.
    pub contests: Vec<super::WiringContest>,
    /// Every grant the act ended, or would end: of an update, one for what the new version
    /// no longer asks or the operator declined; of either, one of any plugin whose service
    /// is gone or passed over once it is made. Each says the plugin may still hold the
    /// credential.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<Vec<super::CredentialGrantEnded>>,
    /// Every credential of another service that would cross to the plugin, each approved
    /// apart from the offer as its `approval` names it.
    pub granting: Vec<super::PluginGranting>,
    /// Every bundled thing the plugin declares it will change.
    ///
    /// The full extent rather than a sample of it: a manifest may change a bundled
    /// setting only through a recipe, and a recipe reaching one no `[[override]]`
    /// names is refused before anything is written.
    pub overrides: Vec<super::PluginOverriding>,
    /// Every proof that has to hold before the plugin is installed, and on a run
    /// that asked them, what each came to.
    pub proofs: Vec<super::PluginProving>,
    /// Every install recipe the act ran, in order, with what each step came to; an
    /// empty list where none ran, which is every rehearsal and every plugin declaring no
    /// install recipe.
    ///
    /// A recipe that did not hold ends the act with a problem carrying the same account,
    /// so this is the account of recipes that held.
    pub recipes_ran: Vec<super::PluginRecipeRan>,
    /// Whether it was written down. A rehearsal leaves this false.
    pub recorded: bool,
    /// Each running service that is not one of the plugin's own and that the act stops and
    /// starts again, by its id: part of the offer. What is downloading in one is read from
    /// the downloads in flight.
    pub restarts: Vec<String>,
    /// What putting the install back came to, where something failed and it was.
    ///
    /// The rollback layer's own report rather than a shape of this verb's: what went
    /// back, and what did not with the reason each is still standing. Absent on a run
    /// that had nothing to put back, which is both a rehearsal and an install that
    /// held.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reversed: Option<super::UndoReversal>,
    /// What asking the egress guard among its services to hold its control server to the
    /// credential its adapter was handed came to, where it was more than held at once:
    /// the guard restarted to take it up, or why it did not. Absent where none of its
    /// services is a guard speaking its contract, and on every rehearsal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secured: Option<String>,
    /// Every adapter that writes the files of the service it fronts.
    pub sharing: Vec<super::PluginSharing>,
    /// Every capability its services provide that another service goes on filling until the
    /// operator chooses the plugin's.
    pub standing_by: Vec<super::StandingBy>,
    /// Every service taking a privileged shape, with what it is given, each approved
    /// apart from the offer.
    pub taking: Vec<super::PluginTaking>,
    /// What the stack's own checks made of the install, or nothing on a run that
    /// asked them nothing.
    ///
    /// The other half of what an install has to establish, and the half a plugin
    /// cannot establish for itself: its proofs say the plugin works, and this says the
    /// stack still does. Absent on a rehearsal, which writes nothing and so has
    /// nothing to hold a reading against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verified: Option<super::PluginVerification>,
    /// The services held back once the install is made, each with what it waits for.
    pub waiting: Vec<super::Waiting>,
    /// What the install settled, said whether or not it was written down.
    pub would: super::PluginInstalled,
}

/// One plugin's install, as it was decided.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginInstalled {
    /// Every row it adds to a register lemonfiber already runs, as the install settled
    /// them, so the doctor reads them off this record rather than off the plugin's files.
    /// Defaulted for a register written before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contributions: Option<Vec<super::Contribution>>,
    /// What the plugin declared about itself: where it is published, whether it was
    /// reviewed, what it claims, what it may change, where it may reach and what it
    /// will hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declared: Option<super::PluginDeclaration>,
    /// Each credential of another service the operator declined to grant it, which waits
    /// on the credentials read until it is granted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<super::PluginGrant>>,
    /// What it does for the operator, in its author's words. Absent alike.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The forms its manifest names its services join.
    ///
    /// Empty on a record written before they were kept, which joins every form, as such a
    /// plugin always ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// The source it was installed from, as the operator named it.
    ///
    /// Empty for a record written before this was kept. A rehearsal's account carries
    /// the source it was asked about, because that is what it would record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Each credential of another service the operator granted it, as a third-party plugin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub granted: Option<Vec<super::PluginGrant>>,
    /// What each image it pins was vouched for when it was installed: signed by a named
    /// key, or unproven and why. Empty where the record carries none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<super::Vouch>>,
    /// When it was installed, as the record stamps every change: whole seconds since
    /// the epoch.
    ///
    /// The install's own stamp, the one its changes are journalled under, so the
    /// listing and the history name the same moment. Absent where the record predates
    /// it, and on an offer's account of what installing would record, which is not yet
    /// stamped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<super::Instant>,
    /// The SHA-256 of the manifest it was installed from, in lower-case hexadecimal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<String>,
    /// Each mark a proof owed one of its services that did not hold left on that service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked: Option<Vec<super::PluginMark>>,
    /// What the plugin calls itself, for a person to read.
    ///
    /// Absent on a record written before it was kept, and never filled in from the id:
    /// a name is the author's, and one made up here would be lemonfiber's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Each of its proofs, by its id, asked of a service an install or an update held back:
    /// owed until an act that starts that service asks it and it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed: Option<Vec<String>>,
    /// The plugin's id: the name it is installed and journalled under.
    pub plugin: String,
    /// Every core capability its services fill, as the install settled them, core names
    /// only, which is what a removal reads to say what would go unfilled. Defaulted for a
    /// register written before the field existed, which reads as filling nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provides: Option<Vec<String>>,
    /// Every recipe it declares: each call in order with the adapter it reaches through,
    /// and every value that could leave for somewhere else.
    ///
    /// Empty for a plugin that declares none and for a record written before these were
    /// kept, so a list is always there to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipes: Option<Vec<super::PluginRecipe>>,
    /// Every proof it declares that asks one of its services a question.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_proofs: Option<Vec<super::PluginRequestProof>>,
    /// The commit it was installed at, where it came from a git source.
    ///
    /// The one commit the revision named at install resolved to, so what was installed
    /// can be told from whatever that source serves now. Empty for a plugin installed
    /// from a directory, which has no revision to name, and for a record written before
    /// this was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Every proof it declares that runs the image's own program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_proofs: Option<Vec<super::PluginRunProof>>,
    /// What was placed, one entry per service the plugin declares.
    pub services: Vec<super::PluginPlaced>,
    /// What signed it: the key the catalogue index it was resolved through verified
    /// against, named with its fingerprint; empty where nothing signed it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signed: Option<String>,
    /// The digest of the plugin's tree it was installed from, `sha256:<hex>`; empty
    /// where the tree could not be read whole, or the record predates it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree: Option<String>,
    /// The plugin's own content version, as it stood when it was installed.
    pub version: String,
}

/// What is installed, and what installing one came to.
///
/// One answer for the reading and for the verb, because they are one question: an
/// operator who has just installed something wants to see it among what they had, and
/// a rehearsal that showed only the new entry would not say what it is joining.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginInstalls {
    /// What this run's reading names itself, so an answer to it can say which reading
    /// it answered; nothing on the reading of what is installed, which offers nothing.
    ///
    /// Named part by part, so an answer refused because something moved is told which
    /// part did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agreement: Option<String>,
    /// What asking for one of a plugin's demand recipes came to, or nothing where none
    /// was asked for.
    ///
    /// Boxed for the reason the install is: it carries a whole recipe, and every other
    /// run's report would otherwise be as large as the one run that asks for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demand: Option<super::PluginDemand>,
    /// Each of lemonfiber's own guards this run moved onto its plugin after its own
    /// change, or on a reading would move, for good and with no yes of its own; one it
    /// could not move stays on offer and says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guards: Option<Vec<super::StackMoveTaken>>,
    /// What this run's install came to, or nothing where it only read.
    ///
    /// Boxed for the reason the update is: it carries a whole account, and every other
    /// run's report would otherwise be as large as the one run that installs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install: Option<super::PluginInstall>,
    /// Every plugin the record holds.
    ///
    /// What it holds, rather than what it would hold: a rehearsal wrote nothing, so
    /// what it settled is in `install` and not here. A listing that counted it
    /// would report an install that did not happen.
    pub installed: Vec<super::PluginInstalled>,
    /// Every answer an installed plugin's adapter gave outside its contract, kept until a
    /// proof it passes clears it: the plugin fills none of those capabilities meanwhile.
    ///
    /// Filled on the reading of what is installed, as `substituted` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nonconforming: Option<Vec<super::PluginNonconforming>>,
    /// What proving a plugin again came to, or nothing where nothing was proved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<super::PluginReproof>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// What this run's removal came to, or nothing where it removed nothing.
    ///
    /// Beside the install rather than in place of it, and never both at once: an
    /// install and a removal are two verbs with two accounts, and a field that held
    /// whichever happened would make a reader ask which one this was before they could
    /// read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal: Option<super::PluginRemoval>,
    /// Whether each installed plugin's source can still be fetched, asked now.
    ///
    /// Filled on the reading of what is installed and nowhere else, for the reason
    /// `substituted` is: it is the one read an operator makes of what each plugin is
    /// doing, and the one moment this machine asks anybody where a plugin came from. A
    /// run that installs, updates or removes one leaves it empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<super::PluginSource>>,
    /// Every capability the operator chose an installed plugin's service to fill.
    ///
    /// Filled on the reading of what is installed, which is the one read of what each
    /// plugin is doing; a run that installs, updates or removes one leaves it empty,
    /// because none of them changes a choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substituted: Option<Vec<super::PluginSubstituted>>,
    /// Whether the stack runs no proxy, so a proxied service is reached on this machine
    /// alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unproxied: Option<bool>,
    /// Each step after the act that did not come through, with why and what to do about it. The
    /// act held and is not undone for it. Absent where every such step came through, where the
    /// act owed none, and on a rehearsal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsettled: Option<Vec<super::Unsettled>>,
    /// The operator's overlay and every service it changes, where there is one: merged
    /// over the project this run would start, and held to nothing lemonfiber vets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unvetted: Option<super::Unvetted>,
    /// What this run's update came to, or nothing where it updated nothing.
    ///
    /// A third field rather than an install and a removal filled in together, for the
    /// reason those two are apart: an update is one operation with one account.
    ///
    /// Boxed because it carries a whole install's account beside the reversal, and
    /// every other run's report would otherwise be as large as the one run that updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update: Option<super::PluginUpdate>,
    /// What is said of each monitor the outside watcher lost to the act, its history with it,
    /// or would lose on a reading, or why it kept one back. Absent where it lost none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub watched: Option<String>,
}

/// What a proof owed a service that did not hold left on it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginMark {
    /// Each proof owed it that did not hold, with what asking it came to: at least one.
    ///
    /// The operator's alone, by the per-run token or the operator's session: absent to every
    /// other credential, which is not that none failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proofs: Option<Vec<super::PluginMarkedProof>>,
    /// The service it is on.
    pub service: String,
    /// Whether it was stopped again, or left running and why.
    pub stands: super::PluginMarkStands,
}

/// Where a marked service was left.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "is")]
#[non_exhaustive]
pub enum PluginMarkStands {
    /// Stopped again.
    #[serde(rename = "stopped")]
    Stopped,
    /// Still running, because it could not be stopped again.
    #[serde(rename = "running")]
    Running {
        /// Why it could not be stopped.
        ///
        /// The operator's alone, as the proofs a mark names are: absent to every other
        /// credential, which is not that there was no reason.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        because: Option<String>,
    },
    /// A value this client was not generated with, as it arrived.
    #[serde(
        untagged,
        deserialize_with = "crate::open::unrecognised::<PluginMarkStands, _>"
    )]
    Unrecognised(serde_json::Value),
}

impl crate::open::Tags for PluginMarkStands {
    const TAG: Option<&str> = Some("is");
    const KNOWN: &[&str] = &["stopped", "running"];
}

/// One proof a mark names, with what asking it came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginMarkedProof {
    /// What asking it came to.
    pub came_to: super::PluginVerdict,
    /// What it establishes, in one line.
    pub establishes: String,
    /// Which of the plugin's services it asks.
    pub of: String,
    /// The proof's id.
    pub proof: String,
    /// The last lines the service it asks wrote, where asking it established nothing; the
    /// operator's alone, and absent to every other credential.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<Vec<String>>,
}

/// One answer a plugin's adapter gave outside a contract it speaks.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginNonconforming {
    /// When it answered so.
    pub at: super::Instant,
    /// The capability it was asked as.
    pub capability: String,
    /// The operation it was asked.
    pub operation: String,
    /// The plugin whose adapter answered.
    pub plugin: String,
    /// What was outside the contract.
    pub why: String,
}

/// One bundled thing a plugin declares it will change.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginOverriding {
    /// Which bundled setting it changes.
    pub setting: String,
    /// What changing it is for.
    pub why: String,
}

/// One value a recipe could carry to one destination, as the operator agrees to it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginPair {
    /// What approving this pair is written as, on the command line and over the web,
    /// where it carries the value to a host outside the stack or carries a release.
    /// Absent on any other pair to a service in this stack, which takes nothing off the
    /// machine or away from the service it came from, and asks for no approval.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval: Option<String>,
    /// The service in this stack the released value was read from, where the pair
    /// releases it. Absent on every other pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Whose value it is, as its input or the step that captures it says; empty where
    /// neither does.
    pub origin: String,
    /// Why the value is carried away from the service it was read from, in the manifest's
    /// own sentence, where the pair releases it. Absent on every other pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<String>,
    /// Where it may be carried, by the name the manifest gives it.
    pub to: String,
    /// What the value is called within the recipe.
    pub value: String,
}

/// One service of an installed plugin, as it was placed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginPlaced {
    /// Every capability it asks for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<Vec<super::PluginAsking>>,
    /// What it asks for there, where it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks_for: Option<String>,
    /// The upstream image and release its image is built on, where its manifest says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub built_on: Option<super::PluginBuiltOn>,
    /// Where inside the container its one configuration directory is mounted.
    ///
    /// Resolved rather than optional. The record answers where the directory is, and
    /// a run that re-derived the fallback would answer for a container it did not
    /// write the day that fallback moved.
    pub config_path: String,
    /// The port inside its container it speaks its contracts on, where it declared one
    /// apart from where it listens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<u16>,
    /// The line its dashboard entry shows beside it: the one its wiring names, or what
    /// the plugin says it does for the operator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The digest that fixes what runs.
    pub digest: String,
    /// Its container fields beyond those above.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<super::ServiceFields>,
    /// The service of the same plugin it stands in front of, as an adapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fronts: Option<String>,
    /// The path it answers over HTTP to say it is up, where its health is asked that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<String>,
    /// Whether its wiring hid it from the dashboard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// The icon its dashboard entry shows, where its wiring names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// The registry path, carrying no pin of its own.
    pub image: String,
    /// The port it answers on inside the stack's network, where it declared one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listens: Option<u16>,
    /// The media it files, in the stack manifest's vocabulary, which decides what it
    /// comes to in each service that asks for what it provides; none in an older record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_types: Option<Vec<String>>,
    /// The memory it expects to need, in MiB, where its manifest declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_mib: Option<u32>,
    /// What it is called, for a reader, which is what its dashboard entry is listed as;
    /// a record written before this was kept lists it by its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The API it answers the stack's other services in, where it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native: Option<String>,
    /// Networks an older record named for it. Nothing reads them: each service's place on
    /// the networks is derived with the project, and a record written now holds none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub networks: Option<Vec<String>>,
    /// What it offers of each of them, as its manifest says; empty where it says nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offers: Option<std::collections::BTreeMap<String, super::OfferedOperations>>,
    /// Every core capability this one service fills, which is what makes it a candidate
    /// when the stack asks for one.
    ///
    /// Per service rather than read off the plugin's whole list, because a wiring
    /// reaches a service and not a plugin: of a plugin's two services, the one that
    /// fills a capability is the one an ask for it would reach. Defaulted for a record
    /// written before this was kept, which reads as filling nothing — a service nothing
    /// is wired to, rather than one wired to on a guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provides: Option<Vec<String>>,
    /// How it is reached, or nothing where it has no listener.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reached: Option<super::PluginReached>,
    /// Where it reaches outside the machine, where it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reaches: Option<String>,
    /// The stack's own service it moves in place of, where it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
    /// The service's id, which is the name its container is written under.
    pub service: String,
    /// The privileged shape lemonfiber writes for it, where it took one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<super::PluginShape>,
    /// Each capability contract it answers as an adapter, as its manifest names it:
    /// `capability@major`, or `capability@major.minor` where it declares a minor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaks: Option<Vec<String>>,
    /// The digest of the starting files kept for its run proofs, where it has any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starting: Option<String>,
    /// The readable name that digest went by when it was installed.
    pub tag: String,
    /// Whether the library is mounted for it.
    pub takes_data: bool,
    /// Each field of the `upstream.json` lemonfiber writes for it as an adapter, to the
    /// id of the plugin's secret that field holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upstream: Option<std::collections::BTreeMap<String, String>>,
}

/// One placeholder a starting file names a secret by, as the plugin ships it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PluginPlaceholder {
    /// The form its value is written in.
    pub form: super::PluginPlaceholderForm,
    /// The secret it names, by its id.
    pub secret: String,
}
