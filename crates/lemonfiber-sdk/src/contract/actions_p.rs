/// `POST /api/actions/play`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct PlayAction {
    /// The id a player keeps for the device it plays on, which a grant, a browser's play
    /// and a channel opened for a browser open a session for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// The thing an action is about, by its id: the title or episode a player's progress
    /// is on or a subtitle is flagged on, by the identifier the shelf lists it under, the
    /// title a member asks for, by the identifier their search listed it under, the wake a
    /// phone confirms, or the cleanup plan the operator applies, by the id drawing it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The pass a browser holds, handed back for a new one around the same session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PlayAction {
    const NAME: &str = "play";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

impl std::fmt::Debug for PlayAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlayAction")
            .field("device", &self.device)
            .field("id", &self.id)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/playback-stats-backfill`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PlaybackStatsBackfillAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PlaybackStatsBackfillAction {
    const NAME: &str = "playback-stats-backfill";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/playback-stats-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PlaybackStatsProveAction {
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PlaybackStatsProveAction {
    const NAME: &str = "playback-stats-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/plugin-install`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct PluginInstallAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// Where a plugin comes from: its name in the catalogue, its directory on this
    /// machine or the `plugin.toml` inside it, or a git repository, at a branch, tag or
    /// commit named after its last `@`. An update given none takes the plugin's own id in
    /// the catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Who the operator names as signing a plugin's images: each a P-256 public key as
    /// `{"pem": …}`, or a keyless identity as `{"issuer": …, "subject": …, "repository": …}`.
    /// Checked for a source the operator names, and never applied to a plugin named from the
    /// catalogue or the bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<super::Signer>>,
    /// Every value a recipe would carry elsewhere that is approved, as `value@destination`,
    /// every privileged shape, as `shape@service`, and every credential granted to a
    /// plugin, as `setting@plugin`, exactly as the reading lists them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Vec<String>>,
    /// Every credential of another service a plugin's reading names that the operator
    /// declines, as `setting@plugin`, exactly as the reading lists it: it does not cross,
    /// and the install or update goes on without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<String>>,
    /// Every value the operator supplies for an input a recipe asks for, as `name=value`.
    /// What follows the `=` may be a secret, and is never repeated back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<String>>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PluginInstallAction {
    const NAME: &str = "plugin-install";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer", "approved", "declined"];
}

impl std::fmt::Debug for PluginInstallAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PluginInstallAction")
            .field("offer", &self.offer)
            .field("source", &self.source)
            .field("signers", &self.signers)
            .field("approved", &self.approved)
            .field("declined", &self.declined)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/plugin-prove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PluginProveAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin an update or a removal acts on, by the id the record of what is
    /// installed lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PluginProveAction {
    const NAME: &str = "plugin-prove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/plugin-remove`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PluginRemoveAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin an update or a removal acts on, by the id the record of what is
    /// installed lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PluginRemoveAction {
    const NAME: &str = "plugin-remove";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer"];
}

/// `POST /api/actions/plugin-run`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct PluginRunAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin an update or a removal acts on, by the id the record of what is
    /// installed lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// The demand recipe a run asks for, by the id the plugin's reading lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    /// Every value a recipe would carry elsewhere that is approved, as `value@destination`,
    /// every privileged shape, as `shape@service`, and every credential granted to a
    /// plugin, as `setting@plugin`, exactly as the reading lists them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Vec<String>>,
    /// Every value the operator supplies for an input a recipe asks for, as `name=value`.
    /// What follows the `=` may be a secret, and is never repeated back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<String>>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PluginRunAction {
    const NAME: &str = "plugin-run";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer", "approved"];
}

impl std::fmt::Debug for PluginRunAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PluginRunAction")
            .field("offer", &self.offer)
            .field("plugin", &self.plugin)
            .field("recipe", &self.recipe)
            .field("approved", &self.approved)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/plugin-update`.
#[derive(Clone, Default, PartialEq, serde::Serialize)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct PluginUpdateAction {
    /// What was read before answering — the offer a repair's yes was read in, the
    /// listing a restore's was, what a replacement would stop — as it named itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer: Option<String>,
    /// The plugin an update or a removal acts on, by the id the record of what is
    /// installed lists it under.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugin: Option<String>,
    /// Where a plugin comes from: its name in the catalogue, its directory on this
    /// machine or the `plugin.toml` inside it, or a git repository, at a branch, tag or
    /// commit named after its last `@`. An update given none takes the plugin's own id in
    /// the catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Who the operator names as signing a plugin's images: each a P-256 public key as
    /// `{"pem": …}`, or a keyless identity as `{"issuer": …, "subject": …, "repository": …}`.
    /// Checked for a source the operator names, and never applied to a plugin named from the
    /// catalogue or the bundle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signers: Option<Vec<super::Signer>>,
    /// Every value a recipe would carry elsewhere that is approved, as `value@destination`,
    /// every privileged shape, as `shape@service`, and every credential granted to a
    /// plugin, as `setting@plugin`, exactly as the reading lists them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Vec<String>>,
    /// Every credential of another service a plugin's reading names that the operator
    /// declines, as `setting@plugin`, exactly as the reading lists it: it does not cross,
    /// and the install or update goes on without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<String>>,
    /// Every value the operator supplies for an input a recipe asks for, as `name=value`.
    /// What follows the `=` may be a secret, and is never repeated back.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Vec<String>>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PluginUpdateAction {
    const NAME: &str = "plugin-update";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &["offer", "approved", "declined"];
}

impl std::fmt::Debug for PluginUpdateAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PluginUpdateAction")
            .field("offer", &self.offer)
            .field("plugin", &self.plugin)
            .field("source", &self.source)
            .field("signers", &self.signers)
            .field("approved", &self.approved)
            .field("declined", &self.declined)
            .field("dry_run", &self.dry_run)
            .finish_non_exhaustive()
    }
}

/// `POST /api/actions/pull`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PullAction {
    /// The forms to act on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forms: Option<Vec<String>>,
    /// Whether to rehearse: write nothing, and answer with what the action would do.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
}

impl crate::Action for PullAction {
    const NAME: &str = "pull";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}

/// `POST /api/actions/push-woken`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct PushWokenAction {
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

impl crate::Action for PushWokenAction {
    const NAME: &str = "push-woken";
    const REHEARSAL: bool = true;
    const CONSENT: &[&str] = &[];
}
