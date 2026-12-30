//! SongPilot Audio Manager library: manifest fetching, verified archive
//! installation, OS update notifications, scheduling, optional account signup,
//! and local loopback web UI.

pub mod installer;
pub mod manifest;
pub mod notify;
pub mod paths;
pub mod scheduler;
pub mod signup;
pub mod state;
pub mod ui;
