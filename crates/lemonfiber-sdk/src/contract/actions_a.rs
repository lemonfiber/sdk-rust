/// `POST /api/actions/accept`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct AcceptAction {
    /// The check a warning is being answered for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
    /// Whether the checks that disturb the running system are included.
    pub disruptive: bool,
}

impl crate::Action for AcceptAction {
    const NAME: &str = "accept";
    const REHEARSAL: bool = false;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/adopt`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AdoptAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for AdoptAction {
    const NAME: &str = "adopt";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/announce-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AnnounceProveAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for AnnounceProveAction {
    const NAME: &str = "announce-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/announce-reload`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AnnounceReloadAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for AnnounceReloadAction {
    const NAME: &str = "announce-reload";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/announce-replay`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AnnounceReplayAction {
    /// What the household's line carries, as `<down>/<up>`, where the operator knows; or the
    /// announce line a replay decides, as the channel delivered it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// The tracker an announce line was announced on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracker: Option<String>,
    /// The one filter an announce line is held against, or every filter where absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for AnnounceReplayAction {
    const NAME: &str = "announce-replay";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/ask`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct AskAction {
    /// Who an action addressed to somebody in the household is for, as they sign in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The thing an action is about, by its id: the title or episode a player's progress
    /// is on or a subtitle is flagged on, by the identifier the shelf lists it under, the
    /// title a member asks for, by the identifier their search listed it under, the wake a
    /// phone confirms, or the cleanup plan the operator applies, by the id drawing it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether the title asked for is a series, a film, music or books, as a page of a
    /// member's search names it: `tv`, `movies`, `music` or `books`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// The seasons of a series asked for. None names every season not already here or
    /// on its way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seasons: Option<Vec<u32>>,
    /// What is asked for within music or books, as a page of a member's search names
    /// it: `album` or `artist`, `book`, `author` or `series`. Absent asks for an album
    /// or a book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The token a page of a member's search vouched for the title asked for with, handed
    /// back as the page gave it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for AskAction {
    const NAME: &str = "ask";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}
