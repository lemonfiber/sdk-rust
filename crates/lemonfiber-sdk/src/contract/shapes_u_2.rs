/// What one wake came to.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct UpkeepReport {
    /// What the line carried and how it is shared, where it could be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<super::Sharing>,
    /// Whether this was a rehearsal: what would have happened, with none of it done.
    ///
    /// Said in a field of its own so that a rehearsal is never told from the real run by
    /// its wording alone.
    pub rehearsed: bool,
    /// Why the line could not be read, where it could not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
    /// Where this copy of lemonfiber stands against the newest one known.
    pub update: super::UpdateReport,
}

/// Where the user the services run as comes from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum UserFrom {
    /// The operator set both `PUID` and `PGID`.
    #[serde(rename = "set")]
    Set,
    /// The operator set one of `PUID` and `PGID`, and the other is the stack
    /// directory's owner's.
    #[serde(rename = "part-set")]
    PartSet,
    /// The operator set neither, so both are the stack directory's owner's, or 1000
    /// where that owner is root or cannot be read.
    #[serde(rename = "stack-owner")]
    StackOwner,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
