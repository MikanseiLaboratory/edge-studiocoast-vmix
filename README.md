# edge-studiocoast-vmix

[![CI](https://github.com/MikanseiLaboratory/edge-studiocoast-vmix/actions/workflows/ci.yml/badge.svg)](https://github.com/MikanseiLaboratory/edge-studiocoast-vmix/actions/workflows/ci.yml)

Studio Coast vMix API for embedded Rust, aligned with [edge-net](https://github.com/sysgrok/edge-net) / Embassy style stacks.

## Layout

- `#![no_std]` + `alloc` library: TCP traits in [`io`](src/io.rs), message codec, session helpers.
- Enable **`std`** for Tokio-based unit tests and the `std_connect` example.

## Build

```sh
cargo check
cargo test --features std
```

## vMix on a microcontroller

1. Implement [`TcpSend`](src/io.rs), [`TcpReceive`](src/io.rs), and [`TcpReceiveBounded`](src/io.rs) for your stack (wrap `embassy-net` `TcpSocket` in a newtype).
2. Use [`encode`](src/message.rs) / [`parse_line`](src/message.rs) for framing, or [`VmixSession`](src/session.rs) for connect + subscribe + poll.

Default TCP port: [`VMIX_TCP_PORT`](src/lib.rs) (8099).

## vMix 30

Version 0.2.0 adds the Replay API commands that shipped with vMix 30:

| Command | Wire | Event |
| --- | --- | --- |
| `VmixCommand::replay_xml` | `REPLAYXML` | `VmixEvent::ReplayXml` |
| `VmixCommand::replay_xml_text(path)` | `REPLAYXMLTEXT <path>` | `VmixEvent::ReplayXmlTextOk` / `…Error` |
| `VmixCommand::replay_events_xml` | `REPLAYEVENTSXML` | `VmixEvent::ReplayEventsXml` |
| `VmixCommand::replay_events_xml_text(path)` | `REPLAYEVENTSXMLTEXT <path>` | `VmixEvent::ReplayEventsXmlTextOk` / `…Error` |

Length-prefixed bodies are announced through `Error::MultiLineBody { kind, length }`
and fetched with `VmixSession::read_xml_body`. Bodies that arrive in the same
packet as their header are kept (previously they stayed in the line buffer), so
small Replay documents are safe on a microcontroller.

vMix 30 also greets every TCP client with `VERSION OK <version>`; it is already
parsed as `VmixEvent::Version`.

## License

MIT OR Apache-2.0.
