//! File › Options › General: the desktop style settings. The macOS style interface, the
//! translucent title area, and the mouse wheel's speed and acceleration.

use egui::Ui;
use serde_json::json;

use super::note;
use crate::WordApp;

/// Mouse wheel speeds offered, in percent of the plain notch.
const WHEEL_SPEEDS: [u16; 12] = [400, 300, 200, 150, 125, 100, 75, 50, 33, 25, 12, 5];
/// Wheel accelerations offered: how many times as far the fastest turn scrolls (1 = off).
const WHEEL_ACCELERATIONS: [u16; 8] = [1, 2, 3, 4, 6, 8, 12, 16];
/// Tint opacities of the translucent title area offered, in percent.
const GLASS_OPACITIES: [u8; 7] = [100, 95, 90, 85, 80, 70, 60];

/// Draws the desktop style settings; each one goes through its `ui.*` command.
pub(super) fn show(app: &mut WordApp, ui: &mut Ui) {
    let mut mac = app.ui.mac_style;
    if ui
        .checkbox(&mut mac, tl!("macOS style interface"))
        .on_hover_text(tl!(
            "A round close button in the title bar, rounded menus that highlight in blue, and the San Francisco interface fonts where they are installed."
        ))
        .changed()
    {
        let _ = app.run("ui.macStyle", json!({"value": mac}));
    }
    // The icons are a choice inside the macOS style: without it there is nothing to switch.
    let mut icons = app.ui.mac_icons;
    if ui
        .add_enabled(app.ui.mac_style, egui::Checkbox::new(&mut icons, tl!("macOS style icons")))
        .on_hover_text(tl!("Line icons in one colour instead of WordCraft's coloured icons. Needs the macOS style interface."))
        .on_disabled_hover_text(tl!("Line icons in one colour instead of WordCraft's coloured icons. Needs the macOS style interface."))
        .changed()
    {
        let _ = app.run("ui.macIcons", json!({"value": icons}));
    }
    // The translucent title area needs a window of the app's own: the web has none.
    if !cfg!(target_arch = "wasm32") {
        glass_top(app, ui);
    }
    ui.horizontal(|ui| {
        let label = ui.label(tl!("Mouse wheel speed:"));
        let current = app.ui.wheel_speed;
        let combo = crate::theme::combo_box(ui.ctx(), craft_ui::ComboBox::from_id_salt("wheel_speed"))
            .selected_text(format!("{current}%"))
            .width(220.0)
            .show_ui(ui, |ui| {
                for v in WHEEL_SPEEDS {
                    if ui.selectable_label(current == v, format!("{v}%")).clicked() {
                        let _ = app.run("ui.wheelSpeed", json!({"percent": v}));
                    }
                }
            });
        combo.response.labelled_by(label.id);
    });
    ui.horizontal(|ui| {
        let label = ui.label(tl!("Mouse wheel acceleration:"));
        let current = app.ui.wheel_acceleration;
        let name = |v: u16| if v <= 1 { tl!("Off").to_string() } else { format!("{v}×") };
        let combo = crate::theme::combo_box(ui.ctx(), craft_ui::ComboBox::from_id_salt("wheel_acceleration"))
            .selected_text(name(current))
            .width(220.0)
            .show_ui(ui, |ui| {
                for v in WHEEL_ACCELERATIONS {
                    if ui.selectable_label(current == v, name(v)).clicked() {
                        let _ = app.run("ui.wheelAcceleration", json!({"gain": v}));
                    }
                }
            });
        combo.response.labelled_by(label.id);
    });
    note(ui, "How far one step of the wheel scrolls, and how much further a fast turn goes. A touchpad keeps its own speed.");
}

/// The translucent title area: its switch, its tint and the note that it shows at the next start.
fn glass_top(app: &mut WordApp, ui: &mut Ui) {
    let mut glass = app.ui.glass_top;
    if ui
        .checkbox(&mut glass, tl!("Translucent title area"))
        .on_hover_text(tl!(
            "The title bar and the tab strip let the desktop behind the window show through, blurred where the window system blurs behind windows."
        ))
        .changed()
    {
        let _ = app.run("ui.glassTop", json!({"value": glass}));
    }
    if app.ui.glass_top {
        ui.horizontal(|ui| {
            let label = ui.label(tl!("Title area opacity:"));
            let current = app.ui.glass_opacity;
            let combo = crate::theme::combo_box(ui.ctx(), craft_ui::ComboBox::from_id_salt("glass_opacity"))
                .selected_text(format!("{current}%"))
                .width(220.0)
                .show_ui(ui, |ui| {
                    for v in GLASS_OPACITIES {
                        if ui.selectable_label(current == v, format!("{v}%")).clicked() {
                            let _ = app.run("ui.glassTop", json!({"opacity": v}));
                        }
                    }
                });
            combo.response.labelled_by(label.id);
        });
    }
    if app.ui.glass_top != app.translucent_window {
        note(ui, "The translucent title area changes the next time WordCraft starts.");
    }
}
