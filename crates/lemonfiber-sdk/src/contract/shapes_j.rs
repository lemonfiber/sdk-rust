/// Why work ended before it finished.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum JobEnding {
    /// Its name was released.
    #[serde(rename = "released")]
    Released,
    /// Nothing asked about it for a whole lease, so it was let go.
    #[serde(rename = "let-go")]
    LetGo,
    /// The services it followed stopped saying anything.
    #[serde(rename = "quiet")]
    Quiet,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}

/// One case, as its recording answered it.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Judged {
    /// The case.
    pub case: String,
    /// The contract it is a case of, as `capability@major`.
    pub contract: String,
    /// Where its recording is, beneath the plugin's source.
    pub recording: String,
    /// Why no recording shows its operation answered, where the plugin says that it offers it
    /// all the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unshown: Option<String>,
    /// What it came to.
    pub verdict: super::Verdict,
}

/// How large a step from one version to another is.
///
/// Named after the part of the version that moved rather than after a size, because
/// that is the fact an operator weighs: a first-number change is where a project puts
/// the work that breaks configurations, and the two behind it are where it puts the
/// work that does not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Jump {
    /// The first number moved.
    #[serde(rename = "major")]
    Major,
    /// The second number moved, and the first did not.
    #[serde(rename = "minor")]
    Minor,
    /// Nothing before the third number moved.
    #[serde(rename = "patch")]
    Patch,
    /// One of the tags is not a run of numbers, so the size of the step is unknown.
    #[serde(rename = "untellable")]
    Untellable,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
