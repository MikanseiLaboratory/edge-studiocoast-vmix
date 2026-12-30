//! Studio Coast vMix TCP API for embedded Rust ([`edge-nal`](https://docs.rs/edge-nal) / Embassy style stacks).
//!
//! `#![no_std]` with [`alloc`]. Enable the `std` feature for Tokio-based unit tests and
//! the `std_connect` example.

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

pub mod acts;
pub mod commands;
mod error;
pub mod io;
pub mod message;
pub mod session;
#[cfg(feature = "std")]
pub mod tcp;

pub use acts::{parse_activators_data, ActivatorsData, MixBus};
pub use commands::{function, function_raw, FunctionQuery};
pub use error::{BodyKind, Error, SessionError};
pub use io::{TcpReceive, TcpReceiveBounded, TcpSend};
pub use message::{
    encode, parse_acts_line, parse_line, ActsEvent, InputNumber, ResponseStatus, TallyResponse,
    TallyState, VmixCommand, VmixResponse, MAX_TALLY_SIZE,
};
pub use session::{
    response_to_event, LineBuffer, PollResult, SessionConfig, VmixEvent, VmixSession,
};
#[cfg(feature = "std")]
pub use tcp::{MockTcp, MockTcpExhausted};

pub const VMIX_TCP_PORT: u16 = 8099;
