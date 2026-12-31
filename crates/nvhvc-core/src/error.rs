use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("unexpected end of bitstream: needed {needed} more bit(s) at bit position {pos}")]
    UnexpectedEof { pos: usize, needed: u32 },

    #[error("exp-golomb value {value} out of range")]
    ExpGolombOverflow {
        /// A sentinel when the prefix itself overflowed.
        value: u64,
    },

    #[error("requested {0} bits in a single operation (maximum is 64)")]
    TooManyBits(u32),

    #[error("no NAL start code (00 00 01) found in stream")]
    NoStartCode,

    #[error("stream contains no SPS NAL unit")]
    NoSps,

    #[error("malformed SPS: {0}")]
    MalformedSps(&'static str),

    #[error("could not find {tool}: {hint}")]
    ToolNotFound { tool: &'static str, hint: String },

    #[error("{tool} failed ({status}): {stderr}")]
    CommandFailed {
        tool: &'static str,
        status: String,
        stderr: String,
    },

    #[error("could not parse {what}: {detail}")]
    Probe { what: &'static str, detail: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
