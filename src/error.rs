use core::fmt;

/// Which XML document a length-prefixed body belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    /// `XML` — the main vMix state document.
    Xml,
    /// `REPLAYXML` — the Replay API document (vMix 30+).
    Replay,
    /// `REPLAYEVENTSXML` — the Replay events document (vMix 30+).
    ReplayEvents,
}

impl BodyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Xml => "XML",
            Self::Replay => "Replay XML",
            Self::ReplayEvents => "Replay events XML",
        }
    }
}

/// Errors from message parsing or the session state machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Line shorter than expected for the command type.
    TooShort,
    /// Unknown or unsupported command keyword.
    UnknownCommand,
    /// Response carries a length-prefixed body (read through the session layer).
    MultiLineBody { kind: BodyKind, length: u64 },
    /// Line exceeded configured maximum length.
    LineTooLong,
    /// Invalid UTF-8 in received bytes.
    InvalidUtf8,
    /// Timed out waiting for vMix during connect or poll.
    Timeout,
    /// Connection closed or read zero bytes.
    Disconnected,
    /// Unexpected protocol state.
    UnexpectedState,
    /// Other static message.
    Other(&'static str),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "buffer too short for vMix line"),
            Self::UnknownCommand => write!(f, "unknown vMix command"),
            Self::MultiLineBody { kind, length } => {
                write!(f, "{} body length {length}", kind.as_str())
            }
            Self::LineTooLong => write!(f, "vMix line exceeds maximum length"),
            Self::InvalidUtf8 => write!(f, "invalid UTF-8 in vMix data"),
            Self::Timeout => write!(f, "timeout waiting for vMix"),
            Self::Disconnected => write!(f, "vMix connection closed"),
            Self::UnexpectedState => write!(f, "unexpected vMix protocol state"),
            Self::Other(s) => write!(f, "{s}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

/// Maps protocol errors or transport backend errors for session helpers.
#[derive(Debug)]
pub enum SessionError<E> {
    Protocol(Error),
    Backend(E),
}

impl<E: fmt::Debug> fmt::Display for SessionError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol(e) => write!(f, "{e}"),
            Self::Backend(e) => write!(f, "{e:?}"),
        }
    }
}

#[cfg(feature = "std")]
impl<E: fmt::Debug + 'static> std::error::Error for SessionError<E> {}
