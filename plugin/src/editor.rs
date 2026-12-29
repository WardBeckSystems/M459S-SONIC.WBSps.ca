// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The front panel of the SONIC plugin, as its XTM (Ward-Beck XTM console) face draws it (SUB MODULE - DIST.WBSps.ca/web/SONIC.ts): the large red MAGIC
//! knob, the amber HEAT lamp and the red IN key at the bottom. The panel is 176 units across × 620 units down, as on
//! the other module plugins.
//!
//! Why a separate file: the egui drawing is only for the plugin window (feature `vst`). Used by: lib.rs.

use crate::plugin::{SonicParameters, Telemetry};
use nih_plug::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{ink, Button, Cap, Face, KnobGeometry, KnobStyle, Led, Size};

/// The width of the panel in drawing units. Why: the same units as the other module plugins.
const PANEL_WIDTH: f32 = 176.0;
/// The length of the panel in drawing units.
const PANEL_LENGTH: f32 = 620.0;

/// Gives the window size of the editor (236 × 806 pixels).
///
/// Why: `SonicParameters` keeps the editor state, and nih-plug needs a start size.
pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(236, 806)
}

/// Makes the egui editor window that draws the panel at about 30 frames per second.
///
/// Why: the host asks the plugin for its editor (`Plugin::editor`).
pub fn create(params: Arc<SonicParameters>, telemetry: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |_, _| {}, move |context, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(ink::RACK)).show(context, |ui| {
            let face = Face::fit_size(ui.max_rect().shrink(8.0), PANEL_WIDTH, PANEL_LENGTH);
            face.panel(ui.painter(), "SONIC");
            draw(ui, &face, setter, &params, &telemetry);
        });
        context.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

/// Draws the MAGIC knob, the HEAT lamp, the IN key and the legends.
///
/// Why: the panel must look like the XTM face. The HEAT lamp uses `Sonic::heat_lit`, the same rule as the Tap and
/// the XTM.
fn draw(ui: &mut egui::Ui, face: &Face, setter: &ParamSetter, parameters: &SonicParameters, telemetry: &Telemetry) {
    let text = |ui: &egui::Ui, across: f32, down: f32, label: &str, size: f32| {
        let (horizontal, vertical) = face.at(across, down);
        face.text(ui.painter(), horizontal, vertical, label, size, ink::LABEL)
    };
    let (horizontal, vertical) = face.at(88.0, 170.0);
    let scale: Vec<(f32, &str)> = (0..=10).map(|mark| (mark as f32 / 10.0, ["0", "", "", "", "", "5", "", "", "", "", "10"][mark])).collect();
    let geometry = KnobGeometry { along: horizontal, across: vertical, size: Size::Large };
    face.knob(ui, setter, &parameters.magic, geometry, KnobStyle { cap: Cap::Red, scale: &scale, ticks: 11 });
    text(ui, 88.0, 250.0, "MAGIC", 12.0);
    let heat = f32::from_bits(telemetry.heat.load(Ordering::Relaxed));
    let (horizontal, vertical) = face.at(88.0, 330.0);
    face.led(ui.painter(), horizontal, vertical, Led::Amber, wbs_inserts::sonic::Sonic::heat_lit(parameters.insert.value(), heat));
    text(ui, 88.0, 352.0, "HEAT", 8.5);
    let (horizontal, vertical) = face.at(88.0, 500.0);
    face.push(ui, setter, &parameters.insert, horizontal, vertical, Size::Large, Button::Red);
    text(ui, 88.0, 535.0, "IN", 9.0);
    text(ui, 88.0, 572.0, "DISTORTION", 8.0);
}
