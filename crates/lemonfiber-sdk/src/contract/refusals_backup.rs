/// `BACKUP-8`: Raised when a capture finds no file to copy.
pub const NOTHING_TO_KEEP: crate::RefusalCode = crate::RefusalCode {
    code: "BACKUP-8",
    name: "NOTHING_TO_KEEP",
    status: 409,
    description: "Raised when a capture finds no file to copy.",
};
