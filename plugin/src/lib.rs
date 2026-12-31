// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! SONIC, the Ward-Beck distortion, as a VST3 / CLAP (CLever Audio Plug-in) plugin (DIST.WBSps.ca).
//!
//! The user asked for it (user, 2026-12-09: "a distortion plugin that has one knob called Magic that just takes the
//! signal and distorts it and mixes in the distortion").
//!
//! The DSP (Digital Signal Processing) is `wbs_inserts::sonic` from Ward-Beck-Plugin-Core. The Audio Tap and the XTM (Ward-Beck XTM console) run the same DSP. This crate
//! adds only the plugin wrapper (feature `vst`) and its panel (editor.rs).
//!
//! # Example
//!
//! ```
//! use wbs_inserts::{sonic::Sonic, InsertProcessor};
//!
//! let mut sonic = Sonic::new();
//! sonic.set_magic(0.5); // MAGIC 5 on the face
//! let mut left = vec![0.5f32; 480];
//! let mut right = left.clone();
//! sonic.process(48_000, &mut [&mut left, &mut right]); // in place, one slice for each channel
//! assert!(Sonic::heat_lit(true, sonic.heat())); // the HEAT lamp
//! ```

/// The DSP: `new`, `set_magic` (0 … 1), `set_insert`, `heat` (dBFS) and `heat_lit`; `process` is in `wbs_inserts::InsertProcessor`.
pub use wbs_inserts::sonic::Sonic;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

/// The VST3 / CLAP plugin: parameters, telemetry and the nih-plug `Plugin`.
///
/// Why: a DAW (Digital Audio Workstation) loads SONIC through this module. It is behind the feature `vst`, so that the DSP builds without nih-plug.
#[cfg(feature = "vst")]
mod plugin {
    use super::Sonic;
    use nih_plug::prelude::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use wbs_inserts::InsertProcessor;

    /// The heat (dBFS of the distortion mixed in), as f32 bits.
    ///
    /// Why: the audio thread writes it and the panel reads it, with no lock.
    #[derive(Default)]
    pub struct Telemetry { pub heat: AtomicU32 }

    /// The parameters of the plugin: IN and MAGIC, and the editor state.
    ///
    /// Why: the DAW saves and automates these. The ids (`ins`, `magic`) must not change, or saved sessions lose them.
    #[derive(Params)]
    pub struct SonicParameters {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "ins"]
        pub insert: BoolParam,
        #[id = "magic"]
        pub magic: FloatParam,
    }

    /// IN on, MAGIC 0 (no change), MAGIC smoothed over 20 milliseconds. Why: a new plugin must not change the audio.
    impl Default for SonicParameters {
        fn default() -> Self {
            SonicParameters {
                editor_state: crate::editor::default_state(),
                insert: BoolParam::new("IN", true),
                magic: FloatParam::new("MAGIC", 0.0, FloatRange::Linear { min: 0.0, max: 1.0 })
                    .with_smoother(SmoothingStyle::Linear(20.0))
                    .with_value_to_string(Arc::new(|value| format!("{:.1}", value * 10.0))),
            }
        }
    }

    /// The SONIC plugin: its parameters, its DSP, the sample rate and the telemetry to the panel.
    ///
    /// Why: nih-plug exports this type as the VST3 and CLAP plugin.
    pub struct Plugin {
        params: Arc<SonicParameters>,
        dsp: Sonic,
        rate: u32,
        telemetry: Arc<Telemetry>,
    }

    /// A plugin at 48 kHz with the default parameters. Why: nih-plug makes the plugin with `Default`.
    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(SonicParameters::default()), dsp: Sonic::new(), rate: 48000, telemetry: Arc::new(Telemetry::default()) }
        }
    }

    /// The plugin interface: stereo or mono in and out, the editor, and the process call.
    ///
    /// Why: nih-plug calls these from the host.
    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS SONIC Distortion";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");
        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        type SysExMessage = ();
        type BackgroundTask = ();

        /// Gives the parameters. Why: nih-plug asks for them.
        fn params(&self) -> Arc<dyn Params> { self.params.clone() }
        /// Gives the panel window. Why: the host shows it.
        fn editor(&mut self, _executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone(), self.telemetry.clone())
        }
        /// Keeps the sample rate. Why: the DSP needs the rate for its filters.
        fn initialize(&mut self, _layout: &AudioIOLayout, buffer_configuration: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
            self.rate = buffer_configuration.sample_rate as u32;
            true
        }
        /// Makes a new DSP. Why: the host asks for a reset when the transport stops or jumps.
        fn reset(&mut self) { self.dsp = Sonic::new(); }
        /// Sets IN and MAGIC, runs the DSP on the buffer, and sends the heat to the panel.
        ///
        /// Why: this is the audio path of the plugin.
        fn process(&mut self, buffer: &mut Buffer, _auxiliary: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set_insert(self.params.insert.value());
            self.dsp.set_magic(self.params.magic.smoothed.next_step(buffer.samples() as u32));
            self.dsp.process(self.rate, buffer.as_slice());
            self.telemetry.heat.store(self.dsp.heat().to_bits(), Ordering::Relaxed);
            ProcessStatus::Normal
        }
    }

    /// The CLAP id and features. Why: a CLAP host lists the plugin with these.
    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.sonic";
        const CLAP_DESCRIPTION: Option<&'static str> = Some("Ward-Beck SONIC: one knob, MAGIC, drives the signal into a soft clipper and mixes the distortion in beside it");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://github.com/WardBeckSystems/M459S-SONIC.WBSps.ca");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Distortion];
    }

    /// The VST3 class id and categories. Why: a VST3 host lists the plugin with these. The class id must not change.
    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-SONIC-Dist01";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Distortion];
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}
