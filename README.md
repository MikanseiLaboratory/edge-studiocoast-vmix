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

## License

Apache-2.0. 
