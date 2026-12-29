//! What the agent writes to the server.

use std::io::BufRead as _;

use tokio::io::{AsyncRead, AsyncWriteExt as _, Stdout};

/// The server's standard input and output, on which its agent speaks to it.
pub(crate) fn transport() -> (impl AsyncRead, Stdout) {
    (standard_input(), tokio::io::stdout())
}

/// The server's standard input, read by a thread that the server's end leaves where it waits: tokio's
/// own is waited for, so that a server ended by a signal would last until its agent wrote or left.
fn standard_input() -> impl AsyncRead {
    let (input, mut read) = tokio::io::duplex(64 << 10);
    let runtime = tokio::runtime::Handle::current();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        loop {
            let read_now = match stdin.fill_buf() {
                Ok([]) => return,
                Ok(bytes) => match runtime.block_on(read.write_all(bytes)) {
                    Ok(()) => bytes.len(),
                    Err(_) => return,
                },
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => 0,
                Err(_) => return,
            };
            stdin.consume(read_now);
        }
    });
    input
}
