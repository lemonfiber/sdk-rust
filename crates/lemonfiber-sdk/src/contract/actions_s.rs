/// `POST /api/actions/search`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct SearchAction {
    /// Whether the checks that disturb the running system are included.
    pub disruptive: bool,
    /// What to follow, named as a person would say it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term: Option<String>,
    /// The season a followed show is narrowed to, or every season where absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub season: Option<u32>,
}

impl crate::Action for SearchAction {
    const NAME: &str = "search";
    const REHEARSAL: bool = false;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/seed`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SeedAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SeedAction {
    const NAME: &str = "seed";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/settings-clear`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SettingsClearAction {
    /// The settings to put back to their defaults, by the names the settings read lists
    /// them under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Vec<String>>,
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SettingsClearAction {
    const NAME: &str = "settings-clear";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/settings-secret`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct SettingsSecretAction {
    /// The secret a value is entered for, as the settings read and a service held back
    /// name it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    /// What to change the key to, or the value a secret is entered with, written as
    /// exactly itself and never where it is debugged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SettingsSecretAction {
    const NAME: &str = "settings-secret";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

impl std::fmt::Debug for SettingsSecretAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SettingsSecretAction")
            .field("secret", &self.secret)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/settings-set`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SettingsSetAction {
    /// Each setting to change, by the name the settings read lists it under, with the
    /// value it is to hold, written as exactly itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<std::collections::BTreeMap<String, String>>,
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SettingsSetAction {
    const NAME: &str = "settings-set";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/space`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SpaceAction {
    /// The categories of what the offer holds as costing nothing to take, orphaned or extracted; all it holds where none is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Vec<String>>,
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SpaceAction {
    const NAME: &str = "space";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/spoke`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SpokeAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SpokeAction {
    const NAME: &str = "spoke";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/stop-seeding`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct StopSeedingAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The completed download the client is to be asked to let go, by the name both
    /// sides use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for StopSeedingAction {
    const NAME: &str = "stop-seeding";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/subtitle-flag`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SubtitleFlagAction {
    /// The language of the subtitle a member flags as wrong, as an ISO 639-1 code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Who an action addressed to somebody in the household is for, as they sign in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The thing an action is about, by its id: the title or episode a player's progress
    /// is on or a subtitle is flagged on, by the identifier the shelf lists it under, the
    /// title a member asks for, by the identifier their search listed it under, the wake a
    /// phone confirms, or the cleanup plan the operator applies, by the id drawing it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SubtitleFlagAction {
    const NAME: &str = "subtitle-flag";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/subtitles-fetch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SubtitlesFetchAction {
    /// The media type a quality choice applies to, or the one item a subtitle fetch is for
    /// is filed as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_type: Option<String>,
    /// The curator's own id for the one item a subtitle fetch is for, as the subtitles read
    /// lists each item missing a language, filed as the media type beside it; every item
    /// missing a wanted language where absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<super::CuratorId>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SubtitlesFetchAction {
    const NAME: &str = "subtitles-fetch";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/subtitles-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SubtitlesProveAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SubtitlesProveAction {
    const NAME: &str = "subtitles-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/support`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SupportAction {
    /// Whether to produce the bundle, rather than say what one would hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write: Option<bool>,
    /// How many log lines to take from each service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs: Option<u32>,
    /// Whether media filenames are shown rather than replaced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filenames: Option<bool>,
    /// The settings to show as they are, named as the bundle names them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reveal: Option<Vec<String>>,
    /// Whether a cost the action would incur was agreed to in advance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirm: Option<bool>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SupportAction {
    const NAME: &str = "support";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["confirm"];
}

/// `POST /api/actions/switch`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SwitchAction {
    /// The forms to act on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Every value a recipe would carry elsewhere that is approved, as `value@destination`,
    /// every privileged shape, as `shape@service`, and every credential granted to a
    /// plugin, as `setting@plugin`, exactly as the reading lists them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Vec<String>>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for SwitchAction {
    const NAME: &str = "switch";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer", "approved"];
}
