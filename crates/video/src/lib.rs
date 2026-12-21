//! routgenie-video: what Routgenie Explorer and the process that plays its videos share (#37).
//!
//! Videos playing in Quick Look are decoded in a process of their own, never in Routgenie Explorer's: a decoder
//! that crashes or hangs costs only its video. On Windows that process is `routgenie.exe --video-host`
//! (Media Foundation); on Linux it is `routgenie-video-host` (GStreamer), a program of its own so that
//! Routgenie Explorer itself never links GStreamer and starts where it isn't installed. The app's
//! `video_host.rs` starts, keeps and ends them.
//!
//! - [`protocol`]: the messages, one JSON object per line.
//! - [`host`]: the host's loop, which plays what Routgenie Explorer asks with a [`host::Player`].
//! - [`ring`] and [`wire`] (Linux): the frames come through memory the host shares with Routgenie Explorer, a
//!   ring of NV12 pictures in a sealed memfd, whose descriptor travels with the `opened` or
//!   `resized` report over the host's socket.
//!
//! This crate is small on purpose: the Linux host links it and GStreamer, and nothing of Routgenie Explorer's
//! user interface. The system calls the shared memory needs live here rather than in
//! routgenie-platform for that reason.

// Tests may unwrap.
#![cfg_attr(
    test,
    expect(clippy::unwrap_used, reason = "a failing test should stop right there")
)]

pub mod host;
pub mod protocol;
#[cfg(target_os = "linux")]
pub mod ring;
#[cfg(target_os = "linux")]
pub mod wire;
