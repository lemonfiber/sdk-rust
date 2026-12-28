/// `KEPT-2`: Raised when everything kept was to be removed while a service still runs.
pub const IN_USE: crate::RefusalCode = crate::RefusalCode {
    code: "KEPT-2",
    name: "IN_USE",
    status: 409,
    description: "Raised when everything kept was to be removed while a service still runs.",
};
