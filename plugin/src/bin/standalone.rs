// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The SONIC plugin as a standalone app: a window with the panel and no DAW (Digital Audio Workstation).
//!
//! Why: a test of the panel and the sound without a DAW (`cargo run --release --features standalone --bin
//! wbs-sonic-standalone`).

/// Starts the standalone plugin. Why: see the file comment.
fn main() {
    nih_plug::nih_export_standalone::<wbs_sonic::Plugin>();
}
