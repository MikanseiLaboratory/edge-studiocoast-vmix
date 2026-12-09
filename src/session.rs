//! Session helpers: line buffering, subscribe-on-connect, poll loop.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::acts::{parse_activators_data, ActivatorsData};
use crate::error::{BodyKind, Error, SessionError};
use crate::io::{TcpReceive, TcpReceiveBounded, TcpSend};
use crate::message::{
    encode, parse_line, ResponseStatus, TallyResponse, VmixCommand, VmixResponse,
};

/// Tunables for connect and read behaviour.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub subscribe_tally: bool,
    pub subscribe_acts: bool,
    pub max_line_len: usize,
    pub read_chunk_size: usize,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            subscribe_tally: true,
            subscribe_acts: true,
            max_line_len: 4096,
            read_chunk_size: 512,
        }
    }
}

/// High-level events delivered to firmware (no callback traits in this crate).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmixEvent {
    Version(String),
    Tally(TallyResponse),
    Acts(ActivatorsData),
    ActsError(String),
    XmlTextOk(String),
    XmlTextError(String),
    Xml(String),
    /// Replay API document (vMix 30+).
    ReplayXml(String),
    ReplayXmlTextOk(String),
    ReplayXmlTextError(String),
    /// Replay events document (vMix 30+).
    ReplayEventsXml(String),
    ReplayEventsXmlTextOk(String),
    ReplayEventsXmlTextError(String),
    Subscribe(String),
    Unsubscribe(String),
}

/// Result of a bounded poll.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PollResult {
    Event(VmixEvent),
    Timeout,
}

/// Accumulates partial TCP reads into CRLF-delimited lines.
#[derive(Debug, Default)]
pub struct LineBuffer {
    buf: Vec<u8>,
    max_line_len: usize,
}

impl LineBuffer {
    #[must_use]
    pub fn new(max_line_len: usize) -> Self {
        Self {
            buf: Vec::new(),
            max_line_len,
        }
    }

    pub fn push_chunk(&mut self, data: &[u8]) -> Result<(), Error> {
        if self.buf.len() + data.len() > self.max_line_len.saturating_mul(4) {
            return Err(Error::LineTooLong);
        }
        self.buf.extend_from_slice(data);
        Ok(())
    }

    /// Returns the next complete line without `\r\n`, if any.
    pub fn pop_line(&mut self) -> Option<String> {
        let pos = self.buf.iter().position(|&b| b == b'\n')?;
        let mut line_bytes = self.buf.drain(..=pos).collect::<Vec<_>>();
        if line_bytes.last() == Some(&b'\n') {
            line_bytes.pop();
        }
        if line_bytes.last() == Some(&b'\r') {
            line_bytes.pop();
        }
        core::str::from_utf8(&line_bytes).ok().map(String::from)
    }

    pub fn clear(&mut self) {
        self.buf.clear();
    }

    /// Number of bytes buffered but not yet consumed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.buf.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    /// Take up to `n` buffered bytes (used for length-prefixed bodies).
    pub fn take_bytes(&mut self, n: usize) -> Vec<u8> {
        let take = n.min(self.buf.len());
        self.buf.drain(..take).collect()
    }
}

/// Live vMix TCP session (transport injected).
pub struct VmixSession {
    pub config: SessionConfig,
    line_buffer: LineBuffer,
    pending_body: Option<(BodyKind, usize)>,
}

impl VmixSession {
    #[must_use]
    pub fn new(config: SessionConfig) -> Self {
        let max = config.max_line_len;
        Self {
            config,
            line_buffer: LineBuffer::new(max),
            pending_body: None,
        }
    }

    /// Send optional subscribe commands after the transport is connected.
    pub async fn subscribe_defaults<T: TcpSend>(
        &self,
        transport: &mut T,
    ) -> Result<(), SessionError<T::Error>> {
        if self.config.subscribe_tally {
            Self::send_cmd(transport, &VmixCommand::subscribe("TALLY")).await?;
        }
        if self.config.subscribe_acts {
            Self::send_cmd(transport, &VmixCommand::subscribe("ACTS")).await?;
        }
        Ok(())
    }

    pub async fn send_cmd<T: TcpSend>(
        transport: &mut T,
        cmd: &VmixCommand,
    ) -> Result<(), SessionError<T::Error>> {
        let bytes = encode(cmd);
        transport
            .write(&bytes)
            .await
            .map_err(SessionError::Backend)?;
        transport.flush().await.map_err(SessionError::Backend)
    }

    /// Read up to `timeout_ms`; returns first parsed event or timeout.
    pub async fn poll<T: TcpReceiveBounded>(
        &mut self,
        transport: &mut T,
        timeout_ms: u32,
    ) -> Result<PollResult, SessionError<T::Error>> {
        if let Some(event) = self.pop_event().map_err(SessionError::Protocol)? {
            return Ok(PollResult::Event(event));
        }
        if self.pending_body.is_some() {
            // A body is waiting: the caller must fetch it with `read_xml_body`.
            return Ok(PollResult::Timeout);
        }

        let mut chunk = [0u8; 512];
        let chunk_len = self.config.read_chunk_size.min(chunk.len());
        match transport
            .read_for(&mut chunk[..chunk_len], timeout_ms)
            .await
        {
            Ok(Some(0)) => return Err(SessionError::Protocol(Error::Disconnected)),
            Ok(Some(n)) => {
                self.line_buffer
                    .push_chunk(&chunk[..n])
                    .map_err(SessionError::Protocol)?;
            }
            Ok(None) => return Ok(PollResult::Timeout),
            Err(e) => return Err(SessionError::Backend(e)),
        }

        if let Some(event) = self.pop_event().map_err(SessionError::Protocol)? {
            Ok(PollResult::Event(event))
        } else {
            Ok(PollResult::Timeout)
        }
    }

    fn pop_event(&mut self) -> Result<Option<VmixEvent>, Error> {
        while let Some(line) = self.line_buffer.pop_line() {
            if let Some(ev) = self.line_to_event(&line)? {
                return Ok(Some(ev));
            }
            if self.pending_body.is_some() {
                // Whatever is left in the buffer belongs to the announced body.
                return Ok(None);
            }
        }
        Ok(None)
    }

    fn line_to_event(&mut self, line: &str) -> Result<Option<VmixEvent>, Error> {
        match parse_line(line) {
            Ok(VmixResponse::Version(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::Version(v)));
            }
            Ok(VmixResponse::Tally(ResponseStatus::Ok(t))) => {
                return Ok(Some(VmixEvent::Tally(t)));
            }
            Ok(VmixResponse::Acts(ResponseStatus::Ok(acts))) => {
                return Ok(Some(VmixEvent::Acts(parse_activators_data(&acts))));
            }
            Ok(VmixResponse::Acts(ResponseStatus::ErDetail(d))) => {
                return Ok(Some(VmixEvent::ActsError(d)));
            }
            Ok(VmixResponse::Acts(ResponseStatus::Er)) => {
                return Ok(Some(VmixEvent::ActsError(String::new())));
            }
            Ok(VmixResponse::XmlText(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::XmlTextOk(v)));
            }
            Ok(VmixResponse::XmlText(ResponseStatus::ErDetail(d))) => {
                return Ok(Some(VmixEvent::XmlTextError(d)));
            }
            Ok(VmixResponse::XmlText(ResponseStatus::Er)) => {
                return Ok(Some(VmixEvent::XmlTextError(String::new())));
            }
            Ok(VmixResponse::ReplayXmlText(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::ReplayXmlTextOk(v)));
            }
            Ok(VmixResponse::ReplayXmlText(ResponseStatus::ErDetail(d))) => {
                return Ok(Some(VmixEvent::ReplayXmlTextError(d)));
            }
            Ok(VmixResponse::ReplayXmlText(ResponseStatus::Er)) => {
                return Ok(Some(VmixEvent::ReplayXmlTextError(String::new())));
            }
            Ok(VmixResponse::ReplayEventsXmlText(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::ReplayEventsXmlTextOk(v)));
            }
            Ok(VmixResponse::ReplayEventsXmlText(ResponseStatus::ErDetail(d))) => {
                return Ok(Some(VmixEvent::ReplayEventsXmlTextError(d)));
            }
            Ok(VmixResponse::ReplayEventsXmlText(ResponseStatus::Er)) => {
                return Ok(Some(VmixEvent::ReplayEventsXmlTextError(String::new())));
            }
            Ok(VmixResponse::Subscribe(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::Subscribe(v)));
            }
            Ok(VmixResponse::Unsubscribe(ResponseStatus::Ok(v))) => {
                return Ok(Some(VmixEvent::Unsubscribe(v)));
            }
            Err(Error::MultiLineBody { kind, length }) => {
                self.pending_body = Some((kind, length as usize));
                return Ok(None);
            }
            Ok(_) => {}
            Err(Error::UnknownCommand) if line == "QUIT" => {}
            Err(e) => return Err(e),
        }
        Ok(None)
    }

    /// Length of the body announced by the last length-prefixed response.
    #[must_use]
    pub fn pending_body_len(&self) -> Option<usize> {
        self.pending_body.map(|(_, length)| length)
    }

    /// Call after `poll` when [`pending_body_len`](Self::pending_body_len) is set.
    ///
    /// Reads `XML`, `REPLAYXML` or `REPLAYEVENTSXML` depending on the header
    /// that announced the body.
    pub async fn read_xml_body<T: TcpReceive>(
        &mut self,
        transport: &mut T,
        buf: &mut [u8],
    ) -> Result<VmixEvent, SessionError<T::Error>> {
        let (kind, need) = self
            .pending_body
            .ok_or(SessionError::Protocol(Error::UnexpectedState))?;
        if buf.len() < need {
            return Err(SessionError::Protocol(Error::TooShort));
        }
        // The header and the body often arrive in the same read, so drain what
        // the line buffer already holds before touching the transport.
        let mut body = self.line_buffer.take_bytes(need);
        while body.len() < need {
            let remaining = need - body.len();
            let n = transport
                .read(&mut buf[..remaining])
                .await
                .map_err(SessionError::Backend)?;
            if n == 0 {
                return Err(SessionError::Protocol(Error::Disconnected));
            }
            body.extend_from_slice(&buf[..n]);
        }
        self.pending_body = None;
        let xml = core::str::from_utf8(&body[..need])
            .map_err(|_| SessionError::Protocol(Error::InvalidUtf8))?
            .trim_end()
            .to_string();
        Ok(match kind {
            BodyKind::Xml => VmixEvent::Xml(xml),
            BodyKind::Replay => VmixEvent::ReplayXml(xml),
            BodyKind::ReplayEvents => VmixEvent::ReplayEventsXml(xml),
        })
    }

    pub fn reset(&mut self) {
        self.line_buffer.clear();
        self.pending_body = None;
    }
}

/// Convert a parsed response into a [`VmixEvent`] when possible.
pub fn response_to_event(resp: VmixResponse) -> Option<VmixEvent> {
    match resp {
        VmixResponse::Version(ResponseStatus::Ok(v)) => Some(VmixEvent::Version(v)),
        VmixResponse::Tally(ResponseStatus::Ok(t)) => Some(VmixEvent::Tally(t)),
        VmixResponse::Acts(ResponseStatus::Ok(acts)) => {
            Some(VmixEvent::Acts(parse_activators_data(&acts)))
        }
        VmixResponse::Acts(ResponseStatus::ErDetail(d)) => Some(VmixEvent::ActsError(d)),
        VmixResponse::Acts(ResponseStatus::Er) => Some(VmixEvent::ActsError(String::new())),
        VmixResponse::XmlText(ResponseStatus::Ok(v)) => Some(VmixEvent::XmlTextOk(v)),
        VmixResponse::XmlText(ResponseStatus::ErDetail(d)) => Some(VmixEvent::XmlTextError(d)),
        VmixResponse::XmlText(ResponseStatus::Er) => Some(VmixEvent::XmlTextError(String::new())),
        VmixResponse::ReplayXmlText(ResponseStatus::Ok(v)) => Some(VmixEvent::ReplayXmlTextOk(v)),
        VmixResponse::ReplayXmlText(ResponseStatus::ErDetail(d)) => {
            Some(VmixEvent::ReplayXmlTextError(d))
        }
        VmixResponse::ReplayXmlText(ResponseStatus::Er) => {
            Some(VmixEvent::ReplayXmlTextError(String::new()))
        }
        VmixResponse::ReplayEventsXmlText(ResponseStatus::Ok(v)) => {
            Some(VmixEvent::ReplayEventsXmlTextOk(v))
        }
        VmixResponse::ReplayEventsXmlText(ResponseStatus::ErDetail(d)) => {
            Some(VmixEvent::ReplayEventsXmlTextError(d))
        }
        VmixResponse::ReplayEventsXmlText(ResponseStatus::Er) => {
            Some(VmixEvent::ReplayEventsXmlTextError(String::new()))
        }
        VmixResponse::Subscribe(ResponseStatus::Ok(v)) => Some(VmixEvent::Subscribe(v)),
        VmixResponse::Unsubscribe(ResponseStatus::Ok(v)) => Some(VmixEvent::Unsubscribe(v)),
        VmixResponse::Xml(ResponseStatus::Ok(body)) => Some(VmixEvent::Xml(body)),
        VmixResponse::ReplayXml(ResponseStatus::Ok(body)) => Some(VmixEvent::ReplayXml(body)),
        VmixResponse::ReplayEventsXml(ResponseStatus::Ok(body)) => {
            Some(VmixEvent::ReplayEventsXml(body))
        }
        _ => None,
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::acts::ActivatorsData;

    #[test]
    fn line_buffer_partial_reads() {
        let mut lb = LineBuffer::new(256);
        lb.push_chunk(b"TALLY OK 01").unwrap();
        assert!(lb.pop_line().is_none());
        lb.push_chunk(b"21\r\nVERSION OK 24.0.1.0\r\n").unwrap();
        assert_eq!(lb.pop_line().unwrap(), "TALLY OK 0121");
        assert_eq!(lb.pop_line().unwrap(), "VERSION OK 24.0.1.0");
    }

    #[test]
    fn session_pop_event_from_buffer() {
        let mut session = VmixSession::new(SessionConfig::default());
        session
            .line_buffer
            .push_chunk(b"ACTS OK Input 2 1\r\n")
            .unwrap();
        match session.pop_event().unwrap().unwrap() {
            VmixEvent::Acts(ActivatorsData::Input(2, true)) => {}
            other => panic!("unexpected {other:?}"),
        }
    }

    #[tokio::test]
    async fn reads_replay_body_that_shares_the_header_packet() {
        use crate::tcp::MockTcp;

        let mut tcp = MockTcp::default();
        let mut session = VmixSession::new(SessionConfig::default());
        // 17 bytes of XML plus the CRLF terminator.
        tcp.push_str("REPLAYXML 19\r\n<replay></replay>\r\n");

        assert_eq!(
            session.poll(&mut tcp, 10).await.unwrap(),
            PollResult::Timeout
        );
        assert_eq!(session.pending_body_len(), Some(19));

        let mut buf = [0u8; 64];
        match session.read_xml_body(&mut tcp, &mut buf).await.unwrap() {
            VmixEvent::ReplayXml(xml) => assert_eq!(xml, "<replay></replay>"),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(session.pending_body_len(), None);
    }

    #[tokio::test]
    async fn reads_replay_events_body_from_the_transport() {
        use crate::tcp::MockTcp;

        let mut tcp = MockTcp::default();
        let mut session = VmixSession::new(SessionConfig::default());
        let body = "<events><list number=\"1\" name=\"\" /></events>";
        let header = alloc::format!("REPLAYEVENTSXML {}\r\n", body.len() + 2);
        session.line_buffer.push_chunk(header.as_bytes()).unwrap();
        tcp.push_str(body);
        tcp.push_str("\r\n");

        assert_eq!(
            session.poll(&mut tcp, 10).await.unwrap(),
            PollResult::Timeout
        );

        let mut buf = [0u8; 128];
        match session.read_xml_body(&mut tcp, &mut buf).await.unwrap() {
            VmixEvent::ReplayEventsXml(xml) => assert_eq!(xml, body),
            other => panic!("unexpected {other:?}"),
        }
    }
}
