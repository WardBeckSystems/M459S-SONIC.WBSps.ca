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
        show(context, setter, &params, &telemetry);
        context.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

/// Shows one frame of the window: the rack background, the module plate and its controls.
///
/// Why: the tests run the same frame with no window.
fn show(context: &egui::Context, setter: &ParamSetter, parameters: &SonicParameters, telemetry: &Telemetry) {
    egui::CentralPanel::default().frame(Frame::NONE.fill(ink::RACK)).show(context, |ui| {
        let face = Face::fit_size(ui.max_rect().shrink(8.0), PANEL_WIDTH, PANEL_LENGTH);
        face.panel(ui.painter(), "SONIC");
        draw(ui, &face, setter, parameters, telemetry);
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use nih_plug::wrapper::state::PluginState;
    use std::sync::Mutex;
    use wbs_panel::egui::{pos2, vec2, Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, Shape};

    /// The centre of the MAGIC knob and of the IN key in a 236 × 806 window (1.25 pixels a drawing unit, from 8, 15.5).
    const MAGIC: Pos2 = pos2(118.0, 228.0);
    const IN_KEY: Pos2 = pos2(118.0, 640.5);

    /// A host that keeps what the panel asks of it: the id of the parameter and, for a change, its normalised value.
    struct Host {
        parameters: Arc<SonicParameters>,
        asked: Mutex<Vec<(&'static str, String, Option<f32>)>>,
    }

    impl Host {
        fn keep(&self, what: &'static str, parameter: ParamPtr, value: Option<f32>) {
            let identifier = self.parameters.param_map().into_iter().find(|(_, known, _)| *known == parameter).expect("a SONIC parameter").0;
            self.asked.lock().unwrap().push((what, identifier, value));
        }
    }

    impl GuiContext for Host {
        fn plugin_api(&self) -> PluginApi {
            PluginApi::Standalone
        }
        fn request_resize(&self) -> bool {
            false
        }
        unsafe fn raw_begin_set_parameter(&self, parameter: ParamPtr) {
            self.keep("begin", parameter, None);
        }
        unsafe fn raw_set_parameter_normalized(&self, parameter: ParamPtr, normalized: f32) {
            self.keep("set", parameter, Some(normalized));
        }
        unsafe fn raw_end_set_parameter(&self, parameter: ParamPtr) {
            self.keep("end", parameter, None);
        }
        fn get_state(&self) -> PluginState {
            unreachable!("the panel keeps no state")
        }
        fn set_state(&self, _state: PluginState) {
            unreachable!("the panel keeps no state")
        }
    }

    /// The panel in a window of the start size, with no screen: one call of `frame` for each frame.
    struct Window {
        context: egui::Context,
        host: Host,
        telemetry: Telemetry,
        time: f64,
    }

    impl Window {
        fn open() -> Window {
            let parameters = Arc::new(SonicParameters::default());
            let mut window = Window {
                context: egui::Context::default(),
                host: Host { parameters, asked: Mutex::default() },
                telemetry: Telemetry::default(),
                time: 0.0,
            };
            window.frame(Vec::new());
            window
        }

        /// Runs one frame with these events and gives what it drew.
        fn frame(&mut self, events: Vec<Event>) -> Vec<Shape> {
            self.time += 0.05;
            let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(236.0, 806.0))), time: Some(self.time), events, ..RawInput::default() };
            let setter = ParamSetter::new(&self.host);
            let output = self.context.run(input, |context| show(context, &setter, &self.host.parameters, &self.telemetry));
            output.shapes.into_iter().map(|clipped| clipped.shape).collect()
        }

        fn button(&mut self, at: Pos2, pressed: bool) {
            self.frame(vec![Event::PointerMoved(at), Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }]);
        }

        fn asked(&self) -> Vec<(&'static str, String, Option<f32>)> {
            std::mem::take(&mut *self.host.asked.lock().unwrap())
        }
    }

    fn step(what: &'static str, identifier: &str, value: Option<f32>) -> (&'static str, String, Option<f32>) {
        (what, identifier.to_string(), value)
    }

    /// Dragging the knob up 50 pixels turns MAGIC up by 0.2 of its travel, inside one host gesture.
    #[test]
    fn dragging_the_knob_turns_magic_up() {
        let mut window = Window::open();
        window.button(MAGIC, true);
        window.frame(vec![Event::PointerMoved(MAGIC - vec2(0.0, 50.0))]);
        window.button(MAGIC - vec2(0.0, 50.0), false);
        let asked = window.asked();
        assert_eq!(asked.first(), Some(&step("begin", "magic", None)), "{asked:?}");
        assert_eq!(asked.last(), Some(&step("end", "magic", None)), "{asked:?}");
        let turned = asked.iter().filter_map(|(_, _, value)| *value).fold(0.0, f32::max);
        assert!((turned - 0.2).abs() < 0.001, "{asked:?}");
        assert!(asked.iter().all(|(_, identifier, _)| identifier == "magic"), "{asked:?}");
    }

    /// One notch of the wheel over the knob turns MAGIC up a hundredth of its travel, and a double click puts it back
    /// where a new SONIC has it.
    #[test]
    fn wheel_nudges_magic_and_double_click_restores_it() {
        let mut window = Window::open();
        window.frame(vec![Event::PointerMoved(MAGIC)]);
        window.frame(vec![Event::MouseWheel { unit: MouseWheelUnit::Point, delta: vec2(0.0, 10.0), modifiers: Modifiers::NONE }]);
        assert_eq!(window.asked(), [step("begin", "magic", None), step("set", "magic", Some(0.01)), step("end", "magic", None)]);
        window.button(MAGIC, true);
        window.button(MAGIC, false);
        assert_eq!(window.asked(), [], "one click turns nothing");
        window.button(MAGIC, true);
        window.button(MAGIC, false);
        assert_eq!(window.asked(), [step("begin", "magic", None), step("set", "magic", Some(0.0)), step("end", "magic", None)]);
    }

    /// A click on the IN key, which starts in, takes it out.
    #[test]
    fn clicking_in_takes_it_out() {
        let mut window = Window::open();
        window.button(IN_KEY, true);
        window.button(IN_KEY, false);
        assert_eq!(window.asked(), [step("begin", "ins", None), step("set", "ins", Some(0.0)), step("end", "ins", None)]);
    }

    /// The panel names its controls, and the HEAT lamp glows only with heat.
    #[test]
    fn labels_and_heat_lamp() {
        let mut window = Window::open();
        window.telemetry.heat.store((-120.0f32).to_bits(), Ordering::Relaxed);
        let cold = window.frame(Vec::new());
        let words: Vec<&str> = cold.iter().filter_map(|shape| if let Shape::Text(text) = shape { Some(text.galley.text()) } else { None }).collect();
        for label in ["SONIC", "MAGIC", "HEAT", "IN", "DISTORTION"] {
            assert!(words.contains(&label), "{label} in {words:?}");
        }
        window.telemetry.heat.store(0.0f32.to_bits(), Ordering::Relaxed);
        let hot = window.frame(Vec::new());
        assert!(hot.len() > cold.len(), "the glow of the lamp: {} shapes cold, {} hot", cold.len(), hot.len());
    }
}
