/// Where a problem stands with respect to being fixed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ProblemState {
    /// A remedy is available here.
    #[serde(rename = "actionable")]
    Actionable,
    /// The operator must act, somewhere else.
    #[serde(rename = "guided")]
    Guided,
    /// lemonfiber can fix this itself.
    #[serde(rename = "remediable")]
    Remediable,
    /// No known remedy; escalation is offered instead.
    #[serde(rename = "unknown")]
    Unknown,
    /// Acknowledged, and not re-shown until it recurs.
    #[serde(rename = "suppressed")]
    Suppressed,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// What one step of a run that stopped part-way came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProblemStep {
    /// What it came to.
    pub came: super::StepCame,
    /// Whether it reached somewhere other than the plugin's own services, which going
    /// back cannot undo.
    pub landed: bool,
    /// The recipe the step belongs to.
    pub recipe: String,
    /// The step's id within it.
    pub step: String,
}

/// Which of a quality profile's two limits a change is to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ProfileLimit {
    /// The least total a release must score to be taken.
    #[serde(rename = "minimum")]
    Minimum,
    /// The total past which nothing is upgraded.
    #[serde(rename = "cutoff")]
    Cutoff,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// A programme on a channel.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Programme {
    /// Its certificate, as the server holds it, where it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certificate: Option<String>,
    /// When it ends, where the server knows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<super::Instant>,
    /// What it is called.
    pub title: String,
}

/// Whether an automation works, in the one shape every automation's read carries it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Proof {
    /// What it ran against, named.
    pub against: String,
    /// When it last ran, in whole Unix seconds; absent where it never has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<u64>,
    /// What the proof came to.
    pub state: super::ProofState,
    /// Why it is not working, in the operator's words; absent where it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What a proof came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ProofState {
    /// It held against real data.
    #[serde(rename = "working")]
    Working,
    /// It has not held, or has not run.
    #[serde(rename = "unproven")]
    Unproven,
    /// It could not be told.
    #[serde(rename = "unknown")]
    Unknown,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One consumer, and how far the rotation reached it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Propagation {
    /// What authenticates with the credential.
    pub consumer: String,
    /// How far the rotation reached it.
    pub reach: super::CredentialReach,
}

/// The honest account of what the credential store protects against.
///
/// Two lists and a sentence, carried as data rather than printed here, so the API
/// serves the same words the terminal prints and neither can drift into a claim the
/// other does not make.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Protection {
    /// What it protects against.
    pub against: Vec<String>,
    /// What it does not protect against.
    pub not_against: Vec<String>,
    /// What the storage is, before any claim about it.
    pub summary: String,
}

/// Which download protocols the operator actually has accounts for.
///
/// A form names both, because a form describes what it *does* rather than what
/// this operator has paid for. Narrowing happens afterwards, so a tunnel is
/// never started with credentials that were never supplied.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Protocols {
    /// A VPN and torrent client are configured.
    pub torrent: bool,
    /// A Usenet provider is configured.
    pub usenet: bool,
}

/// Where every service in this stack comes from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ProvenanceReport {
    /// The services, in the order the stack declares them.
    ///
    /// Every service the manifest holds rather than the ones some form would start:
    /// what is *in* this stack is the question being asked, and an answer narrowed to
    /// what is running would leave the operator unable to ask about the service they
    /// are deciding whether to run.
    pub services: Vec<super::ServiceProvenance>,
}

/// A Usenet provider login the operator supplied, and whether it was proven.
///
/// Its password rides here the way the stack holds its other secrets; `validated`
/// records that the live login took before it was kept, since setup keeps no other.
/// One an earlier version kept unproven carries it off, and the credential inventory
/// reports that one as kept without being proven.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Provider {
    /// The provider's hostname.
    pub host: String,
    /// The account password.
    pub pass: String,
    /// The port it answers NNTP on.
    pub port: u16,
    /// Whether to connect over TLS, as it must be to carry the password.
    pub tls: bool,
    /// The account username.
    pub user: String,
    /// Whether a live login proved the account before it was kept.
    ///
    /// Defaulted when it is absent, for the same reason the indexer's is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validated: Option<bool>,
}

impl std::fmt::Debug for Provider {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Provider")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("tls", &self.tls)
            .field("user", &self.user)
            .field("validated", &self.validated)
            .finish_non_exhaustive()
    }
}

/// Whether a client is fetching at all, where a cap made it a question.
///
/// Apart from the limits above rather than folded in with them, because it answers
/// a different question and a client held to a crawl is not a client that stopped.
/// A word that named both would be the vocabulary this whole path exists to avoid.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Pulling {
    /// It is fetching, or would start on the next thing handed to it.
    #[serde(rename = "fetching")]
    Fetching,
    /// Nothing is moving and nothing new would start.
    #[serde(rename = "stopped")]
    Stopped,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// Every push endpoint, and what became of a removal.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushEndpointListing {
    /// In the order they were registered.
    pub endpoints: Vec<super::ListedPushEndpoint>,
    /// Whether this was a rehearsal: what removing would come to, with nothing removed.
    pub rehearsed: bool,
    /// The endpoint this request removed, where it removed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<String>,
}

/// What a registration is asked with.
#[derive(Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushEndpointsBody {
    /// The phone's `WebPush` secret, in base64url.
    pub auth: String,
    /// The `https` address the phone's `UnifiedPush` distributor gave.
    pub endpoint: String,
    /// What to call it: lower-case letters, digits, dots, dashes and underscores.
    pub name: String,
    /// The phone's `WebPush` public key, in base64url.
    pub p256dh: String,
}

impl std::fmt::Debug for PushEndpointsBody {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PushEndpointsBody")
            .field("endpoint", &self.endpoint)
            .field("name", &self.name)
            .field("p256dh", &self.p256dh)
            .finish_non_exhaustive()
    }
}

/// The body a revocation takes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushEndpointsNameBody {
    /// Whether to answer with what revoking would come to, and revoke nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

/// The public half of the key pair every wake this stack sends is signed with.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PushKey {
    /// An uncompressed P-256 point, in base64url, as a browser subscribes with it.
    pub public_key: String,
}
