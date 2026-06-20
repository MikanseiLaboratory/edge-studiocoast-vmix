//! TCP traits aligned with [`edge_nal`](https://docs.rs/edge-nal) so stacks like
//! `edge-nal-embassy` can be bridged with a small newtype in your firmware crate.
//!
//! This crate does **not** depend on `edge-nal` to keep host `cargo test` free of
//! the `embassy-time` driver symbols pulled by `edge-nal` 0.6.

#![allow(async_fn_in_trait)]

pub use embedded_io_async::ErrorType;

/// Async TCP send (write + flush).
pub trait TcpSend: ErrorType {
    async fn write(&mut self, data: &[u8]) -> Result<(), Self::Error>;
    async fn flush(&mut self) -> Result<(), Self::Error>;
}

/// Async TCP receive.
pub trait TcpReceive: ErrorType {
    async fn read(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error>;
}

/// Bounded wait for readable data (Embassy `select(recv, Timer)` / host `timeout` pattern).
pub trait TcpReceiveBounded: TcpReceive {
    async fn read_for(
        &mut self,
        buf: &mut [u8],
        timeout_ms: u32,
    ) -> Result<Option<usize>, Self::Error>;
}
