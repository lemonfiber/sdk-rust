/// `ADMIT-4`: Raised when a request carried no token, session or key this run admits.
pub const NOT_ADMITTED: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-4",
    name: "NOT_ADMITTED",
    status: 403,
    description: "Raised when a request carried no token, session or key this run admits.",
};

/// `ADMIT-5`: Raised when a request said it came from somewhere this server is not.
pub const ELSEWHERE: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-5",
    name: "ELSEWHERE",
    status: 403,
    description: "Raised when a request said it came from somewhere this server is not.",
};

/// `ADMIT-6`: Raised when an account asked for something that is not its to ask for.
pub const NOT_YOURS: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-6",
    name: "NOT_YOURS",
    status: 403,
    description: "Raised when an account asked for something that is not its to ask for.",
};

/// `ADMIT-7`: Raised when the media server could not say whether an account is still one.
pub const UNCONFIRMED: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-7",
    name: "UNCONFIRMED",
    status: 403,
    description: "Raised when the media server could not say whether an account is still one.",
};

/// `ADMIT-8`: Raised when the password offered at the door was wrong, or none is set.
pub const NOT_THE_PASSWORD: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-8",
    name: "NOT_THE_PASSWORD",
    status: 401,
    description: "Raised when the password offered at the door was wrong, or none is set.",
};

/// `ADMIT-9`: Raised when the door has been given too many wrong passwords lately.
pub const TOO_MANY_ATTEMPTS: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-9",
    name: "TOO_MANY_ATTEMPTS",
    status: 429,
    description: "Raised when the door has been given too many wrong passwords lately.",
};

/// `ADMIT-10`: Raised when what was offered at the door is not a password.
pub const NOT_A_PASSWORD: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-10",
    name: "NOT_A_PASSWORD",
    status: 400,
    description: "Raised when what was offered at the door is not a password.",
};

/// `ADMIT-11`: Raised when a key arrived from another machine over a connection its pin does not verify.
pub const KEY_IN_THE_CLEAR: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-11",
    name: "KEY_IN_THE_CLEAR",
    status: 403,
    description:
        "Raised when a key arrived from another machine over a connection its pin does not verify.",
};

/// `ADMIT-12`: Raised when a key asked for something its scope does not reach.
pub const NOT_FOR_A_KEY: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-12",
    name: "NOT_FOR_A_KEY",
    status: 403,
    description: "Raised when a key asked for something its scope does not reach.",
};

/// `ADMIT-13`: Raised when a claim names an invitation that is not open.
pub const NOT_OPEN: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-13",
    name: "NOT_OPEN",
    status: 401,
    description: "Raised when a claim names an invitation that is not open.",
};

/// `ADMIT-14`: Raised when the password chosen at a claim is shorter than the least this takes.
pub const SHORT_CHOICE: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-14",
    name: "SHORT_CHOICE",
    status: 400,
    description: "Raised when the password chosen at a claim is shorter than the least this takes.",
};

/// `ADMIT-15`: Raised when a sign-in by a code names a handle that waits on nothing for this caller.
pub const CODE_NOT_WAITING: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-15",
    name: "CODE_NOT_WAITING",
    status: 401,
    description:
        "Raised when a sign-in by a code names a handle that waits on nothing for this caller.",
};

/// `ADMIT-16`: Raised when one source has asked for as many codes to sign in by as it may.
pub const TOO_MANY_CODES: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-16",
    name: "TOO_MANY_CODES",
    status: 429,
    description: "Raised when one source has asked for as many codes to sign in by as it may.",
};

/// `ADMIT-17`: Raised when a code to sign in by is asked of a household whose members sign in with a password.
pub const SIGNS_IN_BY_PASSWORD: crate::RefusalCode = crate::RefusalCode {
code: "ADMIT-17",
name: "SIGNS_IN_BY_PASSWORD",
status: 409,
description: "Raised when a code to sign in by is asked of a household whose members sign in with a password.",
};

/// `ADMIT-18`: Raised when what was sent to ask for or finish a sign-in by a code cannot be read.
pub const NOT_A_CODE_REQUEST: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-18",
    name: "NOT_A_CODE_REQUEST",
    status: 400,
    description:
        "Raised when what was sent to ask for or finish a sign-in by a code cannot be read.",
};

/// `ADMIT-19`: Raised when this machine would not supply the bytes a session's secret is made of.
pub const NO_SESSION: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-19",
    name: "NO_SESSION",
    status: 500,
    description:
        "Raised when this machine would not supply the bytes a session's secret is made of.",
};

/// `ADMIT-20`: Raised when a wake is confirmed by the wake cookie without the surface's own header.
pub const WAKE_UNASKED: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-20",
    name: "WAKE_UNASKED",
    status: 403,
    description:
        "Raised when a wake is confirmed by the wake cookie without the surface's own header.",
};

/// `ADMIT-21`: Raised when a claim carries the secret of an invitation somebody used before.
pub const CLAIMED_ALREADY: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-21",
    name: "CLAIMED_ALREADY",
    status: 401,
    description: "Raised when a claim carries the secret of an invitation somebody used before.",
};

/// `ADMIT-22`: Raised when somebody signs in with a one-time code.
pub const CHOOSE_FIRST: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-22",
    name: "CHOOSE_FIRST",
    status: 403,
    description: "Raised when somebody signs in with a one-time code.",
};

/// `ADMIT-23`: Raised when the service that sets an invited person's password did not answer.
pub const CLAIM_UNANSWERED: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-23",
    name: "CLAIM_UNANSWERED",
    status: 503,
    description: "Raised when the service that sets an invited person's password did not answer.",
};

/// `ADMIT-24`: Raised when somebody signs in to an account whose reset was not finished.
pub const RESET_UNFINISHED: crate::RefusalCode = crate::RefusalCode {
    code: "ADMIT-24",
    name: "RESET_UNFINISHED",
    status: 403,
    description: "Raised when somebody signs in to an account whose reset was not finished.",
};
