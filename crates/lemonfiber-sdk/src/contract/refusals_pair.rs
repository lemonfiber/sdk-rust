/// `PAIR-6`: Raised when the certificate phones pin changed since its replacement was read.
pub const CERTIFICATE_MOVED: crate::RefusalCode = crate::RefusalCode {
    code: "PAIR-6",
    name: "CERTIFICATE_MOVED",
    status: 400,
    description: "Raised when the certificate phones pin changed since its replacement was read.",
};
