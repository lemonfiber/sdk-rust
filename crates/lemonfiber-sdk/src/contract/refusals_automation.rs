/// `AUTOMATION-1`: Raised where an automation the stack does not run was asked about or asked to act.
pub const NOT_RUN: crate::RefusalCode = crate::RefusalCode {
    code: "AUTOMATION-1",
    name: "NOT_RUN",
    status: 404,
    description:
        "Raised where an automation the stack does not run was asked about or asked to act.",
};
