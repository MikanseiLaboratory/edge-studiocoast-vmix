//! Tokio TCP example: connect, subscribe, print events.

use edge_studiocoast_vmix::{
    io::TcpReceive, PollResult, SessionConfig, SessionError, TcpReceiveBounded, TcpSend,
    VmixCommand, VmixSession, VMIX_TCP_PORT,
};
use std::io;
use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{timeout, Duration};

struct TokioTcp(TcpStream);

impl embedded_io_async::ErrorType for TokioTcp {
    type Error = io::Error;
}

impl TcpSend for TokioTcp {
    async fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        self.0.write_all(data).await
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        self.0.flush().await
    }
}

impl TcpReceive for TokioTcp {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error> {
        self.0.read(buf).await
    }
}

impl TcpReceiveBounded for TokioTcp {
    async fn read_for(
        &mut self,
        buf: &mut [u8],
        timeout_ms: u32,
    ) -> Result<Option<usize>, Self::Error> {
        match timeout(
            Duration::from_millis(timeout_ms.into()),
            TcpReceive::read(self, buf),
        )
        .await
        {
            Ok(Ok(0)) => Ok(Some(0)),
            Ok(Ok(n)) => Ok(Some(n)),
            Ok(Err(e)) => Err(e),
            Err(_) => Ok(None),
        }
    }
}

fn map_session_err(e: SessionError<io::Error>) -> io::Error {
    match e {
        SessionError::Protocol(p) => io::Error::other(p.to_string()),
        SessionError::Backend(b) => b,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let addr: SocketAddr = format!("{host}:{VMIX_TCP_PORT}").parse()?;

    let stream = TcpStream::connect(addr).await?;
    stream.set_nodelay(true)?;
    let mut transport = TokioTcp(stream);

    let config = SessionConfig::default();
    let mut session = VmixSession::new(config);
    VmixSession::send_cmd(&mut transport, &VmixCommand::version())
        .await
        .map_err(map_session_err)?;
    session
        .subscribe_defaults(&mut transport)
        .await
        .map_err(map_session_err)?;

    for _ in 0..20 {
        match session
            .poll(&mut transport, 500)
            .await
            .map_err(map_session_err)?
        {
            PollResult::Event(ev) => println!("{ev:?}"),
            PollResult::Timeout => {}
        }
    }

    Ok(())
}
