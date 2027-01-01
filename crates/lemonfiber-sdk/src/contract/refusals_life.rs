/// `LIFE-3`: Another run is already working on this stack.
pub const ALREADY_WORKING: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-3",
    name: "ALREADY_WORKING",
    status: 409,
    description: "Another run is already working on this stack.",
};

/// `LIFE-4`: Fetching images is switched off, so there was nothing to fetch with.
pub const REGISTRY_REFUSED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-4",
    name: "REGISTRY_REFUSED",
    status: 400,
    description: "Fetching images is switched off, so there was nothing to fetch with.",
};

/// `LIFE-10`: Raised where a restart names an offer that is not the one a fresh look at the stack builds.
pub const RESTART_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-10",
    name: "RESTART_MOVED",
    status: 400,
    description: "Raised where a restart names an offer that is not the one a fresh look at the stack builds.",
};

/// `LIFE-11`: Raised when a start finds a service's mount source reached through a link.
pub const MOUNT_LINKED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-11",
    name: "MOUNT_LINKED",
    status: 409,
    description: "Raised when a start finds a service's mount source reached through a link.",
};

/// `LIFE-12`: Raised where an `up` or a `switch` names an offer that is not the install a fresh look at the stack offers.
pub const OFFLINE_INSTALL_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-12",
    name: "OFFLINE_INSTALL_MOVED",
    status: 400,
    description: "Raised where an `up` or a `switch` names an offer that is not the install a fresh look at the stack offers.",
};

/// `LIFE-13`: Raised where a start would install a part this build carries and nobody said yes.
pub const OFFLINE_INSTALL_UNANSWERED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-13",
    name: "OFFLINE_INSTALL_UNANSWERED",
    status: 409,
    description: "Raised where a start would install a part this build carries and nobody said yes.",
};

/// `LIFE-14`: Raised where an install a start was agreed to did not hold.
pub const OFFLINE_INSTALL_UNHELD: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-14",
    name: "OFFLINE_INSTALL_UNHELD",
    status: 409,
    description: "Raised where an install a start was agreed to did not hold.",
};

/// `LIFE-15`: Raised where a start would install a part whose install could not be read.
pub const OFFLINE_INSTALL_UNREAD: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-15",
    name: "OFFLINE_INSTALL_UNREAD",
    status: 409,
    description: "Raised where a start would install a part whose install could not be read.",
};

/// `LIFE-16`: Raised when a registry went on refusing an image for its rate limit after every run again of the start, fetch or run that pulls it.
pub const PULL_THROTTLED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-16",
    name: "PULL_THROTTLED",
    status: 503,
    description: "Raised when a registry went on refusing an image for its rate limit after every run again of the start, fetch or run that pulls it.",
};

/// `LIFE-17`: Raised when a start finds a directory of the stack's own on the way to a service's mount source that is another user's.
pub const MOUNT_UNOWNED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-17",
    name: "MOUNT_UNOWNED",
    status: 409,
    description: "Raised when a start finds a directory of the stack's own on the way to a service's mount source that is another user's.",
};

/// `LIFE-18`: Raised when the first start of a service the stack held back could not claim the part in front of it, and stopped it again.
pub const UNCLAIMED_STOPPED: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-18",
    name: "UNCLAIMED_STOPPED",
    status: 409,
    description: "Raised when the first start of a service the stack held back could not claim the part in front of it, and stopped it again.",
};

/// `LIFE-19`: Raised when a part lemonfiber could not claim is still running because stopping it again failed too.
pub const UNCLAIMED_RUNNING: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-19",
    name: "UNCLAIMED_RUNNING",
    status: 500,
    description: "Raised when a part lemonfiber could not claim is still running because stopping it again failed too.",
};

/// `LIFE-20`: Raised when a restart reaches a service waiting for one whose container was never created.
pub const RESTART_UNMET: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-20",
    name: "RESTART_UNMET",
    status: 409,
    description: "Raised when a restart reaches a service waiting for one whose container was never created.",
};

/// `LIFE-22`: Raised when a service that runs on a schedule was still running once an operation that stops the stack for its files had waited for it.
pub const RUN_STILL_GOING: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-22",
    name: "RUN_STILL_GOING",
    status: 409,
    description: "Raised when a service that runs on a schedule was still running once an operation that stops the stack for its files had waited for it.",
};

/// `LIFE-23`: Raised when an act told to wait for the downloads ended its wait on a client that did not say what it is downloading.
pub const CLIENT_SILENT: crate::RefusalCode = crate::RefusalCode {
    code: "LIFE-23",
    name: "CLIENT_SILENT",
    status: 409,
    description: "Raised when an act told to wait for the downloads ended its wait on a client that did not say what it is downloading.",
};
