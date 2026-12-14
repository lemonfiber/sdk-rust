/// `ANNOUNCE-1`: Raised where a replay named no announce line, or one longer than a line can be.
pub const NO_LINE: crate::RefusalCode = crate::RefusalCode {
    code: "ANNOUNCE-1",
    name: "NO_LINE",
    status: 400,
    description: "Raised where a replay named no announce line, or one longer than a line can be.",
};

/// `ANNOUNCE-2`: Raised where a replay named a filter the announce watcher has not loaded.
pub const NO_SUCH_FILTER: crate::RefusalCode = crate::RefusalCode {
    code: "ANNOUNCE-2",
    name: "NO_SUCH_FILTER",
    status: 404,
    description: "Raised where a replay named a filter the announce watcher has not loaded.",
};
