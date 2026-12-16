//! The desktop style preferences (File › Options › General): the macOS style interface, the
//! translucent title area, and the mouse wheel's speed and acceleration. All are view
//! preferences, off or neutral by default, set through `ui.*` commands and kept in `ui.json`.

use super::*;
use egui_kittest::kittest::Queryable;

type Harness = egui_kittest::Harness<'static, WordApp>;

fn styled(mac_style: bool, glass_top: bool, translucent_window: bool) -> Harness {
    let mut a = app();
    a.run("text.insert", json!({"text": "Hello"})).unwrap();
    a.ui.mac_style = mac_style;
    a.ui.glass_top = glass_top;
    a.translucent_window = translucent_window;
    let mut h = harness(a);
    h.run_steps(6);
    h
}

/// The fills of the window-wide rectangles (panel backgrounds) that start above `y`.
fn panel_fills(h: &Harness, y: f32) -> Vec<egui::Color32> {
    fn collect(shape: &egui::Shape, y: f32, out: &mut Vec<egui::Color32>) {
        match shape {
            egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, y, out)),
            egui::Shape::Rect(r) if r.rect.width() > 1400.0 && r.rect.top() < y && r.fill != egui::Color32::TRANSPARENT => out.push(r.fill),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        collect(&clipped.shape, y, &mut out);
    }
    out
}

fn close_commands(h: &Harness) -> usize {
    h.output().viewport_output.values().flat_map(|v| &v.commands).filter(|c| matches!(c, egui::ViewportCommand::Close)).count()
}

#[test]
fn mac_style_is_a_ui_command_and_survives_a_restart() {
    let mut a = app();
    assert!(!a.ui.mac_style, "off by default");
    assert_eq!(a.run("ui.macStyle", json!({})).unwrap(), json!({"macStyle": true}), "no value toggles it");
    assert_eq!(a.run("ui.macStyle", json!({"value": false})).unwrap(), json!({"macStyle": false}));
    assert_eq!(a.run("ui.macStyle", json!({"on": true})).unwrap(), json!({"macStyle": true}));
    for junk in [json!({"value": "yes"}), json!({"value": 1}), json!({"value": null})] {
        assert!(a.run("ui.macStyle", junk).is_err());
    }
    assert!(a.ui.mac_style, "a rejected value keeps the setting");
    let saved = serde_json::to_string(&a.prefs()).unwrap();
    assert!(saved.contains(r#""macStyle":true"#), "{saved}");
    let mut b = app();
    b.apply_prefs(UiState::from_json(saved.as_bytes()).unwrap());
    assert!(b.ui.mac_style, "on after a restart");
    let old = UiState::from_json(br#"{"tab":"Insert","macStyle":"maybe"}"#).unwrap();
    assert!(!old.mac_style, "a garbled value reads as off and costs nothing else");
    let mut c = app();
    c.start_screen();
    assert_eq!(c.run("ui.macStyle", json!({"value": true})).unwrap()["macStyle"], true, "works without a document");
}

#[test]
fn mac_icons_is_a_ui_command_that_only_shows_with_the_mac_style() {
    let mut a = app();
    assert!(!a.ui.mac_icons, "off by default");
    assert_eq!(a.run("ui.macIcons", json!({})).unwrap(), json!({"macIcons": true, "active": false}), "no value toggles it; nothing shows yet");
    assert_eq!(a.run("ui.macIcons", json!({"value": false})).unwrap()["macIcons"], false);
    assert!(a.run("ui.macIcons", json!({"value": "yes"})).is_err());
    a.run("ui.macStyle", json!({"value": true})).unwrap();
    assert_eq!(a.run("ui.macIcons", json!({"on": true})).unwrap(), json!({"macIcons": true, "active": true}));
    let saved = serde_json::to_string(&a.prefs()).unwrap();
    assert!(saved.contains(r#""macIcons":true"#), "{saved}");
    let mut b = app();
    b.apply_prefs(UiState::from_json(saved.as_bytes()).unwrap());
    assert!(b.ui.mac_icons && b.ui.mac_style, "on after a restart");
    assert!(!UiState::from_json(br#"{"macStyle":true}"#).unwrap().mac_icons, "older settings keep the coloured icons");
    // In the window: the style alone keeps the original icons, and the switch follows the command.
    let mut h = styled(true, false, false);
    assert!(theme::mac_style(&h.ctx) && !theme::mac_icons(&h.ctx));
    let t = theme::Tokens::get(&h.ctx);
    assert!(t.mac && !t.mac_icons);
    h.state_mut().run("ui.macIcons", json!({"value": true})).unwrap();
    h.run_steps(3);
    assert!(theme::mac_icons(&h.ctx) && theme::Tokens::get(&h.ctx).mac_icons);
    h.state_mut().run("ui.macStyle", json!({"value": false})).unwrap();
    h.run_steps(3);
    assert!(!theme::mac_icons(&h.ctx) && !theme::Tokens::get(&h.ctx).mac_icons, "the icons go with the style");
    let mut c = app();
    c.start_screen();
    assert_eq!(c.run("ui.macIcons", json!({"value": true})).unwrap()["macIcons"], true, "works without a document");
}

#[test]
fn the_interface_style_follows_the_preference() {
    let mut h = styled(false, false, false);
    assert!(!theme::mac_style(&h.ctx));
    let plain = theme::Tokens::get(&h.ctx);
    assert!(!plain.mac && !plain.glass);
    let plain_title = crate::window_close::geometry(&h.ctx).title_h;
    h.state_mut().run("ui.macStyle", json!({"value": true})).unwrap();
    h.run_steps(4);
    assert!(theme::mac_style(&h.ctx));
    let t = theme::Tokens::get(&h.ctx);
    assert!(t.mac);
    assert_ne!(t.border, plain.border, "the lines between the bars are quieter");
    let v = h.ctx.global_style().visuals.clone();
    assert_eq!(v.menu_corner_radius, egui::CornerRadius::same(9));
    assert_eq!(v.selection.stroke.color, theme::MAC_HIGHLIGHT);
    assert!(crate::window_close::geometry(&h.ctx).title_h < plain_title, "a dialog's title bar is lower");
    // A menu's highlighted row is the system blue with white text.
    let mut menu = (*h.ctx.global_style()).clone();
    theme::mac_menu_style(&mut menu);
    assert_eq!(menu.visuals.widgets.hovered.weak_bg_fill, theme::MAC_HIGHLIGHT);
    assert_eq!(menu.visuals.widgets.hovered.fg_stroke.color, theme::ON_MAC_HIGHLIGHT);
    // And back: the visuals are the plain ones again.
    h.state_mut().run("ui.macStyle", json!({"value": false})).unwrap();
    h.run_steps(4);
    assert!(!theme::Tokens::get(&h.ctx).mac);
    assert_eq!(crate::window_close::geometry(&h.ctx).title_h, plain_title);
    assert_ne!(h.ctx.global_style().visuals.selection.stroke.color, theme::MAC_HIGHLIGHT);
}

#[test]
fn the_title_bar_has_a_close_button_only_in_the_mac_style() {
    let h = styled(false, false, false);
    assert!(h.query_by_label("Close").is_none(), "the desktop's own title bar closes the window");
    let mut h = styled(true, false, false);
    let button = h.get_by_label("Close");
    let rect = button.rect();
    // At the far end of the title bar, past the account button.
    assert!(rect.center().x > 1440.0 - 40.0 && rect.center().y < 38.0, "{rect:?}");
    assert!(rect.center().x > h.get_by_label("Account").rect().right());
    button.click();
    h.step();
    assert_eq!(close_commands(&h), 1, "it asks the window to close, as the desktop's button does");
    // macOS draws its own window buttons: nothing is added there.
    let mut a = app();
    a.ui.mac_style = true;
    a.integrated_titlebar = true;
    let mut h = harness(a);
    h.run_steps(6);
    assert!(h.query_by_label("Close").is_none());
}

/// The web has no window to close and macOS draws its own buttons: only the desktop title bar
/// the app draws gets the button, and only in the macOS style. The desktop app starts without
/// the style (the web build, which may have no settings to read, starts with it).
#[test]
fn the_window_button_is_for_the_desktop_title_bar_only() {
    use crate::chrome::draws_window_close;
    assert!(draws_window_close(true, false, false));
    assert!(!draws_window_close(false, false, false), "not without the macOS style");
    assert!(!draws_window_close(true, true, false), "macOS has its own");
    assert!(!draws_window_close(true, false, true), "the web has no window");
    assert!(!draws_window_close(true, true, true));
    let defaults = UiState::default();
    assert_eq!(defaults.mac_style, cfg!(target_arch = "wasm32"));
    assert!(!defaults.mac_icons && !defaults.glass_top, "the icons and the translucent title area are never on by default");
}

#[test]
fn glass_top_is_a_ui_command_with_a_clamped_tint() {
    let mut a = app();
    assert!(!a.ui.glass_top && a.ui.glass_opacity == crate::GLASS_OPACITY_DEFAULT);
    assert_eq!(a.run("ui.glassTop", json!({})).unwrap(), json!({"glassTop": true, "opacity": 90, "active": false}), "no window to show it yet");
    assert_eq!(a.run("ui.glassTop", json!({"opacity": 75})).unwrap()["glassTop"], true, "the tint alone leaves the switch");
    assert_eq!(a.ui.glass_opacity, 75);
    assert_eq!(a.run("ui.glassTop", json!({"opacity": 5})).unwrap()["opacity"], 40);
    assert_eq!(a.run("ui.glassTop", json!({"opacity": 500, "value": false})).unwrap(), json!({"glassTop": false, "opacity": 100, "active": false}));
    assert!(a.run("ui.glassTop", json!({"opacity": "thick"})).is_err());
    assert!(a.run("ui.glassTop", json!({"value": "on"})).is_err());
    a.translucent_window = true;
    assert_eq!(a.run("ui.glassTop", json!({"value": true})).unwrap()["active"], true);
    let saved = serde_json::to_string(&a.prefs()).unwrap();
    assert!(saved.contains(r#""glassTop":true"#) && saved.contains(r#""glassOpacity":100"#), "{saved}");
    let opacity = |v: Value| UiState::from_json(json!({"glassOpacity": v}).to_string().as_bytes()).unwrap().glass_opacity;
    assert_eq!((opacity(json!(75)), opacity(json!(300)), opacity(json!(0)), opacity(json!("thick"))), (75, 100, 40, 90));
    assert_eq!(UiState::from_json(b"{}").unwrap().glass_opacity, 90);
}

#[test]
fn in_a_transparent_window_the_title_bar_and_tab_strip_are_translucent() {
    let h = styled(false, true, true);
    let t = theme::Tokens::get(&h.ctx);
    assert!(t.glass);
    let (title, tabs) = (t.top_fill(t.title_bar), t.top_fill(t.tab_strip));
    assert!(title.a() > 200 && title.a() < 255, "a hint of the desktop, not a view of it: alpha {}", title.a());
    // The title bar and the tab strip are painted with the tint, and nothing else that spans the
    // window above the page is translucent: the ribbon stays opaque.
    let fills = panel_fills(&h, 60.0);
    assert!(fills.contains(&title) && fills.contains(&tabs), "{fills:?}");
    let ribbon = panel_fills(&h, 200.0);
    assert!(ribbon.contains(&t.ribbon), "{ribbon:?}");
    assert_eq!(ribbon.iter().filter(|c| !c.is_opaque()).count(), fills.iter().filter(|c| !c.is_opaque()).count(), "{ribbon:?}");
    // Both themes keep their text readable over the tint on a mid-grey desktop.
    for t in [theme::Tokens::light(), theme::Tokens::dark()] {
        let t = theme::Tokens { glass: true, glass_alpha: 102, ..t };
        let a = f32::from(t.top_fill(t.title_bar).a()) / 255.0;
        let over = |c: u8| (f32::from(c) * a + 128.0 * (1.0 - a)) as u8;
        let [r, g, b, _] = t.title_bar.to_array();
        let shown = egui::Color32::from_rgb(over(r), over(g), over(b));
        let [tr, tg, tb, _] = t.text.to_array();
        let lum = |r: u8, g: u8, b: u8| 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
        assert!((lum(tr, tg, tb) - lum(shown.r(), shown.g(), shown.b())).abs() > 90.0, "text on the weakest tint, dark {}", t.dark);
    }
}

#[test]
fn an_opaque_window_keeps_an_opaque_title_area() {
    // The preference alone is not enough: without a transparent surface the tint would show the
    // clear colour, so the title area stays as it was.
    let h = styled(false, true, false);
    let t = theme::Tokens::get(&h.ctx);
    assert!(!t.glass && !theme::glass(&h.ctx));
    assert_eq!(t.top_fill(t.title_bar), t.title_bar);
    assert!(panel_fills(&h, 200.0).iter().all(egui::Color32::is_opaque));
    // And with the preference off in a transparent window.
    let h = styled(false, false, true);
    assert!(!theme::glass(&h.ctx));
}

#[test]
fn wheel_speed_and_acceleration_are_ui_commands_and_survive_a_restart() {
    let mut a = app();
    assert_eq!((a.ui.wheel_speed, a.ui.wheel_acceleration), (100, 1));
    assert_eq!(a.run("ui.wheelSpeed", json!({"percent": 50})).unwrap(), json!({"percent": 50}));
    assert_eq!(a.run("ui.wheelSpeed", json!({"percent": 1})).unwrap(), json!({"percent": 5}), "clamped");
    assert_eq!(a.run("ui.wheelSpeed", json!({"percent": 1e9})).unwrap(), json!({"percent": 400}));
    assert!(a.run("ui.wheelSpeed", json!({})).is_err());
    assert!(a.run("ui.wheelSpeed", json!({"percent": "fast"})).is_err());
    assert_eq!(a.run("ui.wheelAcceleration", json!({"gain": 6})).unwrap(), json!({"gain": 6}));
    assert_eq!(a.run("ui.wheelAcceleration", json!({"gain": 0})).unwrap(), json!({"gain": 1}));
    assert_eq!(a.run("ui.wheelAcceleration", json!({"gain": 99})).unwrap(), json!({"gain": 20}));
    assert!(a.run("ui.wheelAcceleration", json!({})).is_err());
    a.run("ui.wheelSpeed", json!({"percent": 200})).unwrap();
    let saved = serde_json::to_string(&a.prefs()).unwrap();
    assert!(saved.contains(r#""wheelSpeed":200"#) && saved.contains(r#""wheelAcceleration":20"#), "{saved}");
    let mut b = app();
    b.apply_prefs(UiState::from_json(saved.as_bytes()).unwrap());
    assert_eq!((b.ui.wheel_speed, b.ui.wheel_acceleration), (200, 20));
    let junk = UiState::from_json(br#"{"wheelSpeed":"x","wheelAcceleration":-3,"tab":"View"}"#).unwrap();
    assert_eq!((junk.wheel_speed, junk.wheel_acceleration), (100, 1));
    let wild = UiState::from_json(br#"{"wheelSpeed":100000,"wheelAcceleration":1000}"#).unwrap();
    assert_eq!((wild.wheel_speed, wild.wheel_acceleration), (400, 20));
}

#[test]
fn wheel_speed_scales_a_notch_in_the_panes() {
    // The page scrolls itself: its share is tested where it is computed (`scroll::tests`).
    let base = egui::InputOptions::default().line_scroll_speed;
    let mut h = styled(false, false, false);
    assert_eq!(h.ctx.options(|o| o.input_options.line_scroll_speed), base);
    h.state_mut().run("ui.wheelSpeed", json!({"percent": 200})).unwrap();
    h.run_steps(2);
    assert_eq!(h.ctx.options(|o| o.input_options.line_scroll_speed), base * 2.0);
    h.state_mut().run("ui.wheelSpeed", json!({"percent": 25})).unwrap();
    h.run_steps(2);
    assert_eq!(h.ctx.options(|o| o.input_options.line_scroll_speed), base * 0.25);
}
