/// `UNDO-5`: Raised when a run moved one of lemonfiber's own guards onto its plugin, which no undo or removal puts back.
pub const MOVED_FOR_GOOD: crate::RefusalCode = crate::RefusalCode {
    code: "UNDO-5",
    name: "MOVED_FOR_GOOD",
    status: 409,
    description: "Raised when a run moved one of lemonfiber's own guards onto its plugin, which no undo or removal puts back.",
};

/// `UNDO-6`: Raised when putting a run back deletes files and nobody said yes to that.
pub const DELETES_FILES: crate::RefusalCode = crate::RefusalCode {
    code: "UNDO-6",
    name: "DELETES_FILES",
    status: 409,
    description: "Raised when putting a run back deletes files and nobody said yes to that.",
};

/// `UNDO-7`: Raised when the yes to the files an undo deletes was given for what has since changed.
pub const DELETION_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "UNDO-7",
    name: "DELETION_MOVED",
    status: 400,
    description:
        "Raised when the yes to the files an undo deletes was given for what has since changed.",
};
