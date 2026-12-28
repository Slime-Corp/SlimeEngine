//! Errors of the channel.

/// Why a connection, a message or a launch failed.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ChannelError {
    /// Reading from or writing to the connection, connecting, listening or starting the program
    /// failed: as the system said, or `PermissionDenied` for a program that runs as another user.
    #[error("the channel for agents failed")]
    Io(#[from] std::io::Error),
    /// The program refused the connection, another token or another version of the core, or a
    /// subscription, as once it stopped.
    #[error("the program refused: {0}")]
    Refused(String),
    /// An answer that the protocol does not hold: a reply that does not read, an event or answer
    /// where none is awaited, or the program's word that it could not read what the tool sent,
    /// after which it closes the connection.
    #[error("not a message of the channel for agents: {0}")]
    Malformed(String),
    /// The core's session refused what came, or what was to be sent: a line that is not a message,
    /// larger than the connection allows, or a request of a family that the program does not
    /// serve.
    #[error("the session of the channel for agents failed")]
    Session(#[from] uwui_agent::AgentError),
    /// A token that is not 32 hexadecimal digits.
    #[error("a token of the channel for agents is 32 hexadecimal digits")]
    MalformedToken,
    /// A text that writes no address ([`Address`](crate::Address)).
    #[error("not an address of the channel for agents: {0:?}")]
    MalformedAddress(String),
    /// The system gave no random bits to draw a token from.
    #[error("the system gives no random bits")]
    Randomness(#[source] getrandom::Error),
    /// The connection broke, or the program sent what is not a message of the protocol, at an
    /// earlier request: the connection is given up.
    #[error("the connection to the program broke at an earlier request: open another")]
    Broken,
    /// The request was cancelled before the program did it, and the program did not do it.
    #[error("the request was cancelled before the program did it")]
    Cancelled,
    /// The program started did not say where it listens within the time given, or ended first.
    #[error("the program started does not listen on its channel for agents: {0}")]
    NotListening(String),
}
