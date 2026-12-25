/// `CRED-4`: Raised where a replacement of the media server's internal certificate answers an offer that is not the one a fresh reading builds.
pub const REPLACEMENT_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "CRED-4",
    name: "REPLACEMENT_MOVED",
    status: 400,
    description: "Raised where a replacement of the media server's internal certificate answers an offer that is not the one a fresh reading builds.",
};

/// `CRED-6`: Raised where a credential given to be kept is refused by the service it is for.
pub const GIVEN_REJECTED: crate::RefusalCode = crate::RefusalCode {
    code: "CRED-6",
    name: "GIVEN_REJECTED",
    status: 400,
    description: "Raised where a credential given to be kept is refused by the service it is for.",
};

/// `CRED-7`: Raised where a credential given to be kept cannot be proven, because nothing answered for the service it is for.
pub const GIVEN_UNANSWERED: crate::RefusalCode = crate::RefusalCode {
    code: "CRED-7",
    name: "GIVEN_UNANSWERED",
    status: 502,
    description: "Raised where a credential given to be kept cannot be proven, because nothing answered for the service it is for.",
};
