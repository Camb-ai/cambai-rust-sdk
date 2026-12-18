pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EndToEndDubbingRequestPayloadMode {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "agentic")]
    Agentic,
}
impl fmt::Display for EndToEndDubbingRequestPayloadMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Standard => "standard",
            Self::Agentic => "agentic",
        };
        write!(f, "{}", s)
    }
}
