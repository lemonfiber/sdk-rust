//! Every type holding a value the contract marks secret, each with a value of it in
//! JSON whose every secret is [`MARKER`].

/// What every secret in [`ALL`] is.
pub(crate) const MARKER: &str = "a-secret-never-shown";

/// Every type holding a value the contract marks secret.
pub(crate) const ALL: &[crate::tests::secrets::Holding] = &[
    crate::tests::secrets::Holding {
        name: "AdministratorReset",
        shown: &["name", "rehearsed", "restored", "signed_out"],
        secrets: &["password"],
        json: ADMINISTRATOR_RESET,
        read: crate::tests::secrets::read::<super::AdministratorReset>,
    },
    crate::tests::secrets::Holding {
        name: "Admitted",
        shown: &["member", "name", "until"],
        secrets: &["token"],
        json: ADMITTED,
        read: crate::tests::secrets::read::<super::Admitted>,
    },
    crate::tests::secrets::Holding {
        name: "DeviceKeysBody",
        shown: &["attestation", "name", "public_key"],
        secrets: &["password"],
        json: DEVICE_KEYS_BODY,
        read: crate::tests::secrets::read::<super::DeviceKeysBody>,
    },
    crate::tests::secrets::Holding {
        name: "DeviceKeysMetadataBody",
        shown: &["metadata"],
        secrets: &["password"],
        json: DEVICE_KEYS_METADATA_BODY,
        read: crate::tests::secrets::read::<super::DeviceKeysMetadataBody>,
    },
    crate::tests::secrets::Holding {
        name: "GrantReport",
        shown: &["granted", "lasts_until", "member", "rehearsed"],
        secrets: &["token"],
        json: GRANT_REPORT,
        read: crate::tests::secrets::read::<super::GrantReport>,
    },
    crate::tests::secrets::Holding {
        name: "Indexer",
        shown: &["url", "validated"],
        secrets: &["key"],
        json: INDEXER,
        read: crate::tests::secrets::read::<super::Indexer>,
    },
    crate::tests::secrets::Holding {
        name: "Invitation",
        shown: &[
            "address",
            "applied",
            "caution",
            "encrypted",
            "hours",
            "link_until",
            "linked",
            "name",
            "own_account",
            "rehearsed",
            "shared_before",
            "signed_out",
            "standing",
            "suspended",
            "unjoinable",
            "with_code",
            "withdrawn",
        ],
        secrets: &["code", "join", "link"],
        json: INVITATION,
        read: crate::tests::secrets::read::<super::Invitation>,
    },
    crate::tests::secrets::Holding {
        name: "KeyClaim",
        shown: &["lapses", "logs", "name", "purpose", "scope"],
        secrets: &["link"],
        json: KEY_CLAIM,
        read: crate::tests::secrets::read::<super::KeyClaim>,
    },
    crate::tests::secrets::Holding {
        name: "KeysBody",
        shown: &[
            "assertion",
            "challenge",
            "claim",
            "device",
            "name",
            "purpose",
            "scope",
            "signature",
        ],
        secrets: &["password"],
        json: KEYS_BODY,
        read: crate::tests::secrets::read::<super::KeysBody>,
    },
    crate::tests::secrets::Holding {
        name: "KeysClaimBody",
        shown: &[],
        secrets: &["claim"],
        json: KEYS_CLAIM_BODY,
        read: crate::tests::secrets::read::<super::KeysClaimBody>,
    },
    crate::tests::secrets::Holding {
        name: "MintedKey",
        shown: &[
            "address", "caution", "logs", "name", "pin", "purpose", "scope",
        ],
        secrets: &["secret"],
        json: MINTED_KEY,
        read: crate::tests::secrets::read::<super::MintedKey>,
    },
    crate::tests::secrets::Holding {
        name: "PlayReport",
        shown: &["id", "lapses", "member", "rehearsed", "unlocated"],
        secrets: &["stream_from"],
        json: PLAY_REPORT,
        read: crate::tests::secrets::read::<super::PlayReport>,
    },
    crate::tests::secrets::Holding {
        name: "Provider",
        shown: &["host", "port", "tls", "user", "validated"],
        secrets: &["pass"],
        json: PROVIDER,
        read: crate::tests::secrets::read::<super::Provider>,
    },
    crate::tests::secrets::Holding {
        name: "PushEndpointsBody",
        shown: &["endpoint", "name", "p256dh"],
        secrets: &["auth"],
        json: PUSH_ENDPOINTS_BODY,
        read: crate::tests::secrets::read::<super::PushEndpointsBody>,
    },
    crate::tests::secrets::Holding {
        name: "SessionBody",
        shown: &["name"],
        secrets: &["claim", "password"],
        json: SESSION_BODY,
        read: crate::tests::secrets::read::<super::SessionBody>,
    },
    crate::tests::secrets::Holding {
        name: "SessionCodeBody",
        shown: &[],
        secrets: &["waiting"],
        json: SESSION_CODE_BODY,
        read: crate::tests::secrets::read::<super::SessionCodeBody>,
    },
    crate::tests::secrets::Holding {
        name: "SetupGuarded",
        shown: &["settings"],
        secrets: &["secrets"],
        json: SETUP_GUARDED,
        read: crate::tests::secrets::read::<super::SetupGuarded>,
    },
    crate::tests::secrets::Holding {
        name: "SignInCode",
        shown: &["approve_at", "lapses_at"],
        secrets: &["code", "waiting"],
        json: SIGN_IN_CODE,
        read: crate::tests::secrets::read::<super::SignInCode>,
    },
    crate::tests::secrets::Holding {
        name: "TunedReport",
        shown: &[
            "channel",
            "fingerprint",
            "lapses",
            "member",
            "rehearsed",
            "stream",
            "unlocated",
        ],
        secrets: &["direct", "transcoded"],
        json: TUNED_REPORT,
        read: crate::tests::secrets::read::<super::TunedReport>,
    },
    crate::tests::secrets::Holding {
        name: "CompanionCertificateAction",
        shown: &["offer", "dry_run"],
        secrets: &["password"],
        json: COMPANION_CERTIFICATE_ACTION,
        read: crate::tests::secrets::read::<super::actions::CompanionCertificateAction>,
    },
    crate::tests::secrets::Holding {
        name: "ConfigSetAction",
        shown: &["wait", "key", "confirm", "dry_run"],
        secrets: &["value"],
        json: CONFIG_SET_ACTION,
        read: crate::tests::secrets::read::<super::actions::ConfigSetAction>,
    },
    crate::tests::secrets::Holding {
        name: "DeviceApproveAction",
        shown: &["dry_run"],
        secrets: &["code"],
        json: DEVICE_APPROVE_ACTION,
        read: crate::tests::secrets::read::<super::actions::DeviceApproveAction>,
    },
    crate::tests::secrets::Holding {
        name: "PlayAction",
        shown: &["device", "id", "dry_run"],
        secrets: &["pass"],
        json: PLAY_ACTION,
        read: crate::tests::secrets::read::<super::actions::PlayAction>,
    },
    crate::tests::secrets::Holding {
        name: "PluginInstallAction",
        shown: &[
            "offer", "source", "signers", "approved", "declined", "dry_run",
        ],
        secrets: &["inputs"],
        json: PLUGIN_INSTALL_ACTION,
        read: crate::tests::secrets::read::<super::actions::PluginInstallAction>,
    },
    crate::tests::secrets::Holding {
        name: "PluginRunAction",
        shown: &["offer", "plugin", "recipe", "approved", "dry_run"],
        secrets: &["inputs"],
        json: PLUGIN_RUN_ACTION,
        read: crate::tests::secrets::read::<super::actions::PluginRunAction>,
    },
    crate::tests::secrets::Holding {
        name: "PluginUpdateAction",
        shown: &[
            "offer", "plugin", "source", "signers", "approved", "declined", "dry_run",
        ],
        secrets: &["inputs"],
        json: PLUGIN_UPDATE_ACTION,
        read: crate::tests::secrets::read::<super::actions::PluginUpdateAction>,
    },
    crate::tests::secrets::Holding {
        name: "SettingsSecretAction",
        shown: &["secret", "dry_run"],
        secrets: &["value"],
        json: SETTINGS_SECRET_ACTION,
        read: crate::tests::secrets::read::<super::actions::SettingsSecretAction>,
    },
];

const ADMINISTRATOR_RESET: &str = "{\"name\":\"shown\",\"password\":\"a-secret-never-shown\",\"rehearsed\":false,\"restored\":false,\"signed_out\":[]}";

const ADMITTED: &str =
    "{\"member\":null,\"name\":null,\"token\":\"a-secret-never-shown\",\"until\":0}";

const DEVICE_KEYS_BODY: &str = "{\"attestation\":null,\"name\":\"shown\",\"password\":\"a-secret-never-shown\",\"public_key\":null}";

const DEVICE_KEYS_METADATA_BODY: &str =
    "{\"metadata\":\"shown\",\"password\":\"a-secret-never-shown\"}";

const GRANT_REPORT: &str = "{\"granted\":false,\"lasts_until\":\"shown\",\"member\":\"shown\",\"rehearsed\":false,\"token\":\"a-secret-never-shown\"}";

const INDEXER: &str = "{\"key\":\"a-secret-never-shown\",\"url\":\"shown\",\"validated\":null}";

const INVITATION: &str = "{\"address\":\"shown\",\"applied\":null,\"caution\":null,\"code\":\"a-secret-never-shown\",\"encrypted\":null,\"hours\":0,\"join\":\"a-secret-never-shown\",\"link\":\"a-secret-never-shown\",\"link_until\":null,\"linked\":\"made\",\"name\":\"shown\",\"own_account\":null,\"rehearsed\":false,\"shared_before\":false,\"signed_out\":[],\"standing\":\"made\",\"suspended\":[],\"unjoinable\":null,\"with_code\":false,\"withdrawn\":[]}";

const KEY_CLAIM: &str = "{\"lapses\":0,\"link\":\"a-secret-never-shown\",\"logs\":null,\"name\":\"shown\",\"purpose\":\"home-assistant\",\"scope\":\"shown\"}";

const KEYS_BODY: &str = "{\"assertion\":null,\"challenge\":null,\"claim\":null,\"device\":null,\"name\":\"shown\",\"password\":\"a-secret-never-shown\",\"purpose\":\"shown\",\"scope\":\"shown\",\"signature\":null}";

const KEYS_CLAIM_BODY: &str = "{\"claim\":\"a-secret-never-shown\"}";

const MINTED_KEY: &str = "{\"address\":null,\"caution\":null,\"logs\":null,\"name\":\"shown\",\"pin\":null,\"purpose\":\"home-assistant\",\"scope\":\"shown\",\"secret\":\"a-secret-never-shown\"}";

const PLAY_REPORT: &str = "{\"id\":\"shown\",\"lapses\":null,\"member\":\"shown\",\"rehearsed\":false,\"stream_from\":\"a-secret-never-shown\",\"unlocated\":null}";

const PROVIDER: &str = "{\"host\":\"shown\",\"pass\":\"a-secret-never-shown\",\"port\":0,\"tls\":false,\"user\":\"shown\",\"validated\":null}";

const PUSH_ENDPOINTS_BODY: &str = "{\"auth\":\"a-secret-never-shown\",\"endpoint\":\"shown\",\"name\":\"shown\",\"p256dh\":\"shown\"}";

const SESSION_BODY: &str =
    "{\"claim\":\"a-secret-never-shown\",\"name\":null,\"password\":\"a-secret-never-shown\"}";

const SESSION_CODE_BODY: &str = "{\"waiting\":\"a-secret-never-shown\"}";

const SETUP_GUARDED: &str =
    "{\"secrets\":{\"a-secret-never-shown\":\"a-secret-never-shown\"},\"settings\":null}";

const SIGN_IN_CODE: &str = "{\"approve_at\":null,\"code\":\"a-secret-never-shown\",\"lapses_at\":0,\"waiting\":\"a-secret-never-shown\"}";

const TUNED_REPORT: &str = "{\"channel\":\"shown\",\"direct\":\"a-secret-never-shown\",\"fingerprint\":null,\"lapses\":null,\"member\":\"shown\",\"rehearsed\":false,\"stream\":null,\"transcoded\":\"a-secret-never-shown\",\"unlocated\":null}";

const COMPANION_CERTIFICATE_ACTION: &str =
    "{\"dry_run\":null,\"offer\":null,\"password\":\"a-secret-never-shown\"}";

const CONFIG_SET_ACTION: &str = "{\"confirm\":null,\"dry_run\":null,\"key\":null,\"value\":\"a-secret-never-shown\",\"wait\":null}";

const DEVICE_APPROVE_ACTION: &str = "{\"code\":\"a-secret-never-shown\",\"dry_run\":null}";

const PLAY_ACTION: &str =
    "{\"device\":null,\"dry_run\":null,\"id\":null,\"pass\":\"a-secret-never-shown\"}";

const PLUGIN_INSTALL_ACTION: &str = "{\"approved\":null,\"declined\":null,\"dry_run\":null,\"inputs\":[\"a-secret-never-shown\"],\"offer\":null,\"signers\":null,\"source\":null}";

const PLUGIN_RUN_ACTION: &str = "{\"approved\":null,\"dry_run\":null,\"inputs\":[\"a-secret-never-shown\"],\"offer\":null,\"plugin\":null,\"recipe\":null}";

const PLUGIN_UPDATE_ACTION: &str = "{\"approved\":null,\"declined\":null,\"dry_run\":null,\"inputs\":[\"a-secret-never-shown\"],\"offer\":null,\"plugin\":null,\"signers\":null,\"source\":null}";

const SETTINGS_SECRET_ACTION: &str =
    "{\"dry_run\":null,\"secret\":null,\"value\":\"a-secret-never-shown\"}";
