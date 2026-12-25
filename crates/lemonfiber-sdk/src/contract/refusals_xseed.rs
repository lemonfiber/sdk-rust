/// `XSEED-1`: Raised where a cross-seed search was asked while the torrent client refuses the credential the tool holds for it.
pub const HALTED: crate::RefusalCode = crate::RefusalCode {
    code: "XSEED-1",
    name: "HALTED",
    status: 409,
    description: "Raised where a cross-seed search was asked while the torrent client refuses the credential the tool holds for it.",
};

/// `XSEED-2`: Raised where a cross-seed search was asked while the link directory and a source root are not on one filesystem.
pub const CROSS_DEVICE: crate::RefusalCode = crate::RefusalCode {
    code: "XSEED-2",
    name: "CROSS_DEVICE",
    status: 409,
    description: "Raised where a cross-seed search was asked while the link directory and a source root are not on one filesystem.",
};
