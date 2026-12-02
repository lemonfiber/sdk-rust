/// What an operation with no bound on it is waiting for.
///
/// A case rather than a sentence, so what an operation is waiting for is a value
/// something can be asked about. The words are built from it in one place below;
/// a phrase carried here instead would be a phrase every later surface had to
/// parse back into the fact it came from.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum Awaiting {
    /// Everything still coming down has finished arriving.
    #[serde(rename = "downloads")]
    Downloads,
    /// A form's images have come down the line.
    #[serde(rename = "images")]
    Images,
    /// A value this client was not generated with, as it arrived.
    #[serde(untagged)]
    Unrecognised(String),
}
