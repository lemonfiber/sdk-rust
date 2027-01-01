/// `UPDATE-2`: Raised when the service an update was narrowed to is not one the stack declares.
pub const NO_SUCH_SERVICE: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-2",
    name: "NO_SUCH_SERVICE",
    status: 404,
    description: "Raised when the service an update was narrowed to is not one the stack declares.",
};

/// `UPDATE-3`: Raised when transfers are still in flight and the run was told neither to wait nor to interrupt them.
pub const STILL_TRANSFERRING: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-3",
    name: "STILL_TRANSFERRING",
    status: 409,
    description: "Raised when transfers are still in flight and the run was told neither to wait nor to interrupt them.",
};

/// `UPDATE-4`: Raised when the stack came down for a backup that was not made, and something of it would not start again.
pub const CAPTURE_LEFT_IT_DOWN: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-4",
    name: "CAPTURE_LEFT_IT_DOWN",
    status: 500,
    description: "Raised when the stack came down for a backup that was not made, and something of it would not start again.",
};

/// `UPDATE-5`: Raised where an update names an offer that is not the one a fresh look at the releases builds.
pub const UPDATE_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-5",
    name: "UPDATE_MOVED",
    status: 400,
    description: "Raised where an update names an offer that is not the one a fresh look at the releases builds.",
};

/// `UPDATE-6`: Raised when the stack came down for a backup that was not made, and runs again.
pub const BACKUP_NOT_MADE: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-6",
    name: "BACKUP_NOT_MADE",
    status: 500,
    description: "Raised when the stack came down for a backup that was not made, and runs again.",
};

/// `UPDATE-7`: Raised when an update of a plugin that was cut off could not be put back.
pub const CUT_OFF: crate::RefusalCode = crate::RefusalCode {
    code: "UPDATE-7",
    name: "CUT_OFF",
    status: 500,
    description: "Raised when an update of a plugin that was cut off could not be put back.",
};
