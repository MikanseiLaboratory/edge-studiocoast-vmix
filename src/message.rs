//! vMix TCP wire messages: command encode and response line parse.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::acts::{parse_activators_data, ActivatorsData};
use crate::error::{BodyKind, Error};

/// Default maximum tally slots (vMix default).
pub const MAX_TALLY_SIZE: usize = 1000;

/// Input number type (1-based when parsed from ACTS).
pub type InputNumber = u16;

/// Outbound vMix TCP command.
///
/// The `Replay*` variants wrap the vMix 30 Replay API:
/// `REPLAYXML`, `REPLAYXMLTEXT`, `REPLAYEVENTSXML` and `REPLAYEVENTSXMLTEXT`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmixCommand {
    Version,
    Function { name: String, query: Option<String> },
    Acts { event: String },
    Xml,
    XmlText { path: String },
    ReplayXml,
    ReplayXmlText { path: String },
    ReplayEventsXml,
    ReplayEventsXmlText { path: String },
    Subscribe { topic: String },
    Unsubscribe { topic: String },
    Quit,
}

impl VmixCommand {
    pub fn version() -> Self {
        Self::Version
    }

    pub fn function(name: impl Into<String>, query: Option<String>) -> Self {
        Self::Function {
            name: name.into(),
            query,
        }
    }

    pub fn acts(event: impl Into<String>) -> Self {
        Self::Acts {
            event: event.into(),
        }
    }

    pub fn xml() -> Self {
        Self::Xml
    }

    pub fn xmltext(path: impl Into<String>) -> Self {
        Self::XmlText { path: path.into() }
    }

    pub fn replay_xml() -> Self {
        Self::ReplayXml
    }

    pub fn replay_xml_text(path: impl Into<String>) -> Self {
        Self::ReplayXmlText { path: path.into() }
    }

    pub fn replay_events_xml() -> Self {
        Self::ReplayEventsXml
    }

    pub fn replay_events_xml_text(path: impl Into<String>) -> Self {
        Self::ReplayEventsXmlText { path: path.into() }
    }

    pub fn subscribe(topic: impl Into<String>) -> Self {
        Self::Subscribe {
            topic: topic.into(),
        }
    }

    pub fn unsubscribe(topic: impl Into<String>) -> Self {
        Self::Unsubscribe {
            topic: topic.into(),
        }
    }

    pub fn quit() -> Self {
        Self::Quit
    }
}

/// Serialize a command to CRLF-terminated bytes (vMix TCP wire format).
pub fn encode(cmd: &VmixCommand) -> Vec<u8> {
    match cmd {
        VmixCommand::Version => b"VERSION\r\n".to_vec(),
        VmixCommand::Function { name, query } => {
            let mut out = Vec::from(b"FUNCTION ");
            out.extend_from_slice(name.as_bytes());
            if let Some(q) = query {
                out.push(b' ');
                out.extend_from_slice(q.as_bytes());
            }
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::Acts { event } => {
            let mut out = Vec::from(b"ACTS ");
            out.extend_from_slice(event.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::Xml => b"XML\r\n".to_vec(),
        VmixCommand::XmlText { path } => {
            let mut out = Vec::from(b"XMLTEXT ");
            out.extend_from_slice(path.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::ReplayXml => b"REPLAYXML\r\n".to_vec(),
        VmixCommand::ReplayXmlText { path } => {
            let mut out = Vec::from(b"REPLAYXMLTEXT ");
            out.extend_from_slice(path.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::ReplayEventsXml => b"REPLAYEVENTSXML\r\n".to_vec(),
        VmixCommand::ReplayEventsXmlText { path } => {
            let mut out = Vec::from(b"REPLAYEVENTSXMLTEXT ");
            out.extend_from_slice(path.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::Subscribe { topic } => {
            let mut out = Vec::from(b"SUBSCRIBE ");
            out.extend_from_slice(topic.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::Unsubscribe { topic } => {
            let mut out = Vec::from(b"UNSUBSCRIBE ");
            out.extend_from_slice(topic.as_bytes());
            out.extend_from_slice(b"\r\n");
            out
        }
        VmixCommand::Quit => b"QUIT\r\n".to_vec(),
    }
}

/// Parsed response status wrapper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResponseStatus<T> {
    Ok(T),
    Er,
    /// vMix `ACTS ER …` / `XMLTEXT ER …` trailing text.
    ErDetail(String),
    Unknown,
}

/// Per-input tally from a `TALLY OK` line (0-indexed position in the string).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TallyState {
    Off,
    Program,
    Preview,
    Unknown,
}

/// Tally grid (position 0 = input 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TallyResponse {
    pub states: Vec<TallyState>,
}

/// Raw ACTS fields before typed parsing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActsEvent {
    pub event: String,
    pub input: String,
    pub value: String,
}

/// Inbound vMix TCP response (single line, except XML body handled separately).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VmixResponse {
    Version(ResponseStatus<String>),
    Tally(ResponseStatus<TallyResponse>),
    Acts(ResponseStatus<ActsEvent>),
    Function(ResponseStatus<Option<String>>),
    Xml(ResponseStatus<String>),
    XmlText(ResponseStatus<String>),
    ReplayXml(ResponseStatus<String>),
    ReplayXmlText(ResponseStatus<String>),
    ReplayEventsXml(ResponseStatus<String>),
    ReplayEventsXmlText(ResponseStatus<String>),
    Subscribe(ResponseStatus<String>),
    Unsubscribe(ResponseStatus<String>),
}

/// Parse one CRLF-terminated line (without trailing `\r\n`).
pub fn parse_line(line: &str) -> Result<VmixResponse, Error> {
    let line = line.trim_end_matches('\r').trim_end_matches('\n');

    // `*TEXT` values keep everything after the status, spaces included.
    if let Some(result) = parse_text_value(line, "XMLTEXT", BodyKind::Xml) {
        return result.map(VmixResponse::XmlText);
    }
    if let Some(result) = parse_text_value(line, "REPLAYXMLTEXT", BodyKind::Replay) {
        return result.map(VmixResponse::ReplayXmlText);
    }
    if let Some(result) = parse_text_value(line, "REPLAYEVENTSXMLTEXT", BodyKind::ReplayEvents) {
        return result.map(VmixResponse::ReplayEventsXmlText);
    }

    let mut iter = line.split_whitespace();
    match iter.next() {
        Some("VERSION") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                return Ok(VmixResponse::Version(ResponseStatus::Er));
            }
            let version = iter.next().ok_or(Error::TooShort)?;
            Ok(VmixResponse::Version(ResponseStatus::Ok(version.into())))
        }
        Some("TALLY") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                return Ok(VmixResponse::Tally(ResponseStatus::Er));
            }
            let tally_str = iter.next().ok_or(Error::TooShort)?;
            let mut states = Vec::new();
            for byte in tally_str.bytes().take(MAX_TALLY_SIZE) {
                states.push(match byte {
                    b'0' => TallyState::Off,
                    b'1' => TallyState::Program,
                    b'2' => TallyState::Preview,
                    _ => TallyState::Unknown,
                });
            }
            Ok(VmixResponse::Tally(ResponseStatus::Ok(TallyResponse {
                states,
            })))
        }
        Some("ACTS") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                let detail: Vec<&str> = iter.collect();
                return Ok(VmixResponse::Acts(ResponseStatus::ErDetail(
                    detail.join(" "),
                )));
            }
            if status != "OK" {
                return Ok(VmixResponse::Acts(ResponseStatus::Unknown));
            }
            let event = iter.next().ok_or(Error::TooShort)?;
            let input = iter.next().ok_or(Error::TooShort)?;
            let value = iter.next().unwrap_or("");
            Ok(VmixResponse::Acts(ResponseStatus::Ok(ActsEvent {
                event: event.into(),
                input: input.into(),
                value: value.into(),
            })))
        }
        Some("FUNCTION") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                let body: Vec<&str> = iter.collect();
                let detail = if body.is_empty() {
                    String::new()
                } else {
                    body.join(" ")
                };
                return Ok(VmixResponse::Function(ResponseStatus::ErDetail(detail)));
            }
            // vMix 30 answers `FUNCTION OK Function completed successfully.`
            let body: Vec<&str> = iter.collect();
            let body = if body.is_empty() {
                None
            } else {
                Some(body.join(" "))
            };
            Ok(VmixResponse::Function(ResponseStatus::Ok(body)))
        }
        Some("XML") => {
            let status = iter.next();
            if status == Some("ER") {
                return Ok(VmixResponse::Xml(ResponseStatus::Er));
            }
            if let Some(len_str) = status {
                if let Ok(len) = len_str.parse::<u64>() {
                    return Err(Error::MultiLineBody {
                        kind: BodyKind::Xml,
                        length: len,
                    });
                }
            }
            Err(Error::TooShort)
        }
        Some("REPLAYXML") => match iter.next() {
            Some("ER") => Ok(VmixResponse::ReplayXml(ResponseStatus::Er)),
            Some(len_str) => match len_str.parse::<u64>() {
                Ok(length) => Err(Error::MultiLineBody {
                    kind: BodyKind::Replay,
                    length,
                }),
                Err(_) => Err(Error::TooShort),
            },
            None => Err(Error::TooShort),
        },
        Some("REPLAYEVENTSXML") => match iter.next() {
            Some("ER") => Ok(VmixResponse::ReplayEventsXml(ResponseStatus::Er)),
            Some(len_str) => match len_str.parse::<u64>() {
                Ok(length) => Err(Error::MultiLineBody {
                    kind: BodyKind::ReplayEvents,
                    length,
                }),
                Err(_) => Err(Error::TooShort),
            },
            None => Err(Error::TooShort),
        },
        Some("SUBSCRIBE") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                return Ok(VmixResponse::Subscribe(ResponseStatus::Er));
            }
            let body = iter.next().ok_or(Error::TooShort)?;
            Ok(VmixResponse::Subscribe(ResponseStatus::Ok(body.into())))
        }
        Some("UNSUBSCRIBE") => {
            let status = iter.next().ok_or(Error::TooShort)?;
            if status == "ER" {
                return Ok(VmixResponse::Unsubscribe(ResponseStatus::Er));
            }
            let body = iter.next().ok_or(Error::TooShort)?;
            Ok(VmixResponse::Unsubscribe(ResponseStatus::Ok(body.into())))
        }
        Some("QUIT") => Err(Error::UnknownCommand),
        _ => Err(Error::UnknownCommand),
    }
}

/// Parse `<COMMAND> OK|ER [value]` or a length-prefixed multiline value.
///
/// The value may contain spaces (titles, tags, event names), so it is kept as
/// one string instead of being split into tokens.
fn parse_text_value(
    line: &str,
    command: &str,
    kind: BodyKind,
) -> Option<Result<ResponseStatus<String>, Error>> {
    let rest = line.strip_prefix(command)?;
    let rest = rest.strip_prefix(' ').unwrap_or(rest);
    if let Some(value) = rest.strip_prefix("OK") {
        return Some(Ok(ResponseStatus::Ok(value.trim_start().to_string())));
    }
    if let Some(value) = rest.strip_prefix("ER") {
        return Some(Ok(ResponseStatus::ErDetail(value.trim().to_string())));
    }
    if let Ok(length) = rest.trim().parse::<u64>() {
        return Some(Err(Error::MultiLineBody { kind, length }));
    }
    Some(Ok(ResponseStatus::Unknown))
}

/// Parse ACTS line into typed [`ActivatorsData`].
pub fn parse_acts_line(line: &str) -> Result<ResponseStatus<ActivatorsData>, Error> {
    match parse_line(line)? {
        VmixResponse::Acts(status) => match status {
            ResponseStatus::Ok(acts) => Ok(ResponseStatus::Ok(parse_activators_data(&acts))),
            ResponseStatus::ErDetail(d) => Ok(ResponseStatus::ErDetail(d)),
            ResponseStatus::Er => Ok(ResponseStatus::Er),
            ResponseStatus::Unknown => Ok(ResponseStatus::Unknown),
        },
        _ => Err(Error::UnexpectedState),
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn encode_version() {
        assert_eq!(encode(&VmixCommand::version()), b"VERSION\r\n");
    }

    #[test]
    fn encode_function_cut_no_query() {
        assert_eq!(
            encode(&VmixCommand::function("Cut", None)),
            b"FUNCTION Cut\r\n"
        );
    }

    #[test]
    fn encode_function_fade_with_query() {
        assert_eq!(
            encode(&VmixCommand::function(
                "Fade",
                Some(String::from("Duration=200")),
            )),
            b"FUNCTION Fade Duration=200\r\n"
        );
    }

    #[test]
    fn encode_subscribe_tally() {
        assert_eq!(
            encode(&VmixCommand::subscribe("TALLY")),
            b"SUBSCRIBE TALLY\r\n"
        );
    }

    #[test]
    fn parse_tally_ok() {
        let r = parse_line("TALLY OK 0121").unwrap();
        match r {
            VmixResponse::Tally(ResponseStatus::Ok(t)) => {
                assert_eq!(t.states.len(), 4);
                assert_eq!(t.states[0], TallyState::Off);
                assert_eq!(t.states[1], TallyState::Program);
                assert_eq!(t.states[2], TallyState::Preview);
                assert_eq!(t.states[3], TallyState::Program);
            }
            _ => panic!("expected tally"),
        }
    }

    #[test]
    fn parse_acts_ok() {
        let r = parse_line("ACTS OK Input 3 1").unwrap();
        match r {
            VmixResponse::Acts(ResponseStatus::Ok(a)) => {
                assert_eq!(a.event, "Input");
                assert_eq!(a.input, "3");
                assert_eq!(a.value, "1");
            }
            _ => panic!("expected acts"),
        }
    }

    #[test]
    fn parse_acts_er() {
        let r = parse_line("ACTS ER No Input").unwrap();
        match r {
            VmixResponse::Acts(ResponseStatus::ErDetail(d)) => assert_eq!(d, "No Input"),
            _ => panic!("expected acts er"),
        }
    }

    #[test]
    fn parse_xmltext_ok() {
        let r = parse_line("XMLTEXT OK 5").unwrap();
        match r {
            VmixResponse::XmlText(ResponseStatus::Ok(v)) => assert_eq!(v, "5"),
            _ => panic!("expected xmltext ok"),
        }
    }

    #[test]
    fn parse_xml_multiline() {
        let err = parse_line("XML 37").unwrap_err();
        assert_eq!(
            err,
            Error::MultiLineBody {
                kind: BodyKind::Xml,
                length: 37
            }
        );
    }

    #[test]
    fn encode_replay_commands() {
        assert_eq!(encode(&VmixCommand::replay_xml()), b"REPLAYXML\r\n");
        assert_eq!(
            encode(&VmixCommand::replay_events_xml()),
            b"REPLAYEVENTSXML\r\n"
        );
        assert_eq!(
            encode(&VmixCommand::replay_xml_text("replay/@channelMode")),
            b"REPLAYXMLTEXT replay/@channelMode\r\n"
        );
        assert_eq!(
            encode(&VmixCommand::replay_events_xml_text("events/list[1]/@name")),
            b"REPLAYEVENTSXMLTEXT events/list[1]/@name\r\n"
        );
    }

    #[test]
    fn parse_replay_multiline_headers() {
        assert_eq!(
            parse_line("REPLAYXML 492").unwrap_err(),
            Error::MultiLineBody {
                kind: BodyKind::Replay,
                length: 492
            }
        );
        assert_eq!(
            parse_line("REPLAYEVENTSXML 570").unwrap_err(),
            Error::MultiLineBody {
                kind: BodyKind::ReplayEvents,
                length: 570
            }
        );
    }

    #[test]
    fn parse_replay_text_values_keep_spaces() {
        match parse_line("REPLAYXMLTEXT OK AB").unwrap() {
            VmixResponse::ReplayXmlText(ResponseStatus::Ok(v)) => assert_eq!(v, "AB"),
            other => panic!("{other:?}"),
        }
        match parse_line("REPLAYEVENTSXMLTEXT OK List 1").unwrap() {
            VmixResponse::ReplayEventsXmlText(ResponseStatus::Ok(v)) => assert_eq!(v, "List 1"),
            other => panic!("{other:?}"),
        }
        match parse_line("REPLAYXMLTEXT ER Unknown Error").unwrap() {
            VmixResponse::ReplayXmlText(ResponseStatus::ErDetail(d)) => {
                assert_eq!(d, "Unknown Error")
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn parse_function_ok_keeps_the_full_message() {
        // vMix 30 answers `FUNCTION OK Function completed successfully.`
        match parse_line("FUNCTION OK Function completed successfully.").unwrap() {
            VmixResponse::Function(ResponseStatus::Ok(Some(body))) => {
                assert_eq!(body, "Function completed successfully.")
            }
            other => panic!("{other:?}"),
        }
    }
}
