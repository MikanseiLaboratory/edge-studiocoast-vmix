//! TCP test helpers (`std` feature).

#![cfg(feature = "std")]

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::fmt;

use crate::io::{ErrorType, TcpReceive, TcpReceiveBounded, TcpSend};
use embedded_io_async::{Error as EioError, ErrorKind};

/// [`MockTcp`] ran out of preloaded bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MockTcpExhausted;

impl fmt::Display for MockTcpExhausted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MockTcp inbound queue is empty")
    }
}

impl EioError for MockTcpExhausted {
    fn kind(&self) -> ErrorKind {
        ErrorKind::NotFound
    }
}

#[cfg(feature = "std")]
impl core::error::Error for MockTcpExhausted {}

/// In-memory TCP stream for unit tests (`std` feature).
#[derive(Default)]
pub struct MockTcp {
    pub inbound: VecDeque<u8>,
    pub outbound: Vec<u8>,
}

impl MockTcp {
    pub fn push_str(&mut self, s: &str) {
        self.inbound.extend(s.bytes());
    }
}

impl ErrorType for MockTcp {
    type Error = MockTcpExhausted;
}

impl TcpSend for MockTcp {
    async fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        self.outbound.extend_from_slice(data);
        Ok(())
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl TcpReceive for MockTcp {
    async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
        if self.inbound.is_empty() {
            return Err(MockTcpExhausted);
        }
        let n = buffer.len().min(self.inbound.len());
        for (dst, src) in buffer[..n].iter_mut().zip(self.inbound.drain(..n)) {
            *dst = src;
        }
        Ok(n)
    }
}

impl TcpReceiveBounded for MockTcp {
    async fn read_for(
        &mut self,
        buffer: &mut [u8],
        _timeout_ms: u32,
    ) -> Result<Option<usize>, Self::Error> {
        match self.read(buffer).await {
            Ok(n) => Ok(Some(n)),
            Err(MockTcpExhausted) => Ok(None),
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::session::{SessionConfig, VmixSession};

    #[tokio::test]
    async fn mock_subscribe_and_read_tally() {
        let mut tcp = MockTcp::default();
        let session_cfg = SessionConfig::default();
        let session = VmixSession::new(session_cfg.clone());

        VmixSession::subscribe_defaults(&session, &mut tcp)
            .await
            .unwrap();
        assert!(core::str::from_utf8(&tcp.outbound)
            .unwrap()
            .contains("SUBSCRIBE TALLY"));

        tcp.push_str("TALLY OK 010\r\n");
        let mut live = VmixSession::new(session_cfg);
        match live.poll(&mut tcp, 10).await.unwrap() {
            crate::session::PollResult::Event(crate::session::VmixEvent::Tally(t)) => {
                assert_eq!(t.states.len(), 3);
            }
            other => panic!("{other:?}"),
        }
    }
}
