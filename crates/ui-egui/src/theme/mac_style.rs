//! The macOS style interface and the translucent title area (File › Options › General): two view
//! preferences for desktops themed like macOS. Both are recorded in the egui context, so
//! [`Tokens::get`](super::Tokens::get), the visuals and the widgets that draw differently with
//! them read one place.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

use super::Tokens;

fn mac_style_id() -> egui::Id {
    egui::Id::unique("wordcraft.mac_style")
}

/// Whether the macOS style interface is on in this context (see [`set_mac_style`]).
pub fn mac_style(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(mac_style_id())).unwrap_or(false)
}

/// Records the macOS style interface preference, for [`Tokens::get`](super::Tokens::get),
/// [`install_visuals`](super::install_visuals) and the widgets that draw differently with it.
/// Call `install_visuals` and install the fonts again after changing it.
pub fn set_mac_style(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(mac_style_id(), on));
}

fn mac_icons_id() -> egui::Id {
    egui::Id::unique("wordcraft.mac_icons")
}

/// Whether the icons are the macOS style ones in this context: the outline set, in one colour.
/// They are a preference of their own (see [`set_mac_icons`]) that only shows while
/// [`mac_style`] is on; without it the macOS style keeps WordCraft's own coloured icons.
pub fn mac_icons(ctx: &egui::Context) -> bool {
    mac_style(ctx) && ctx.data(|d| d.get_temp::<bool>(mac_icons_id())).unwrap_or(false)
}

/// Records the macOS style icons preference, for [`mac_icons`] and [`Tokens::get`](super::Tokens::get).
pub fn set_mac_icons(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(mac_icons_id(), on));
}

fn glass_id() -> egui::Id {
    egui::Id::unique("wordcraft.glass")
}

/// The alpha of the translucent title area's tint in this context, when it is translucent (see
/// [`set_glass`]).
pub fn glass_alpha(ctx: &egui::Context) -> Option<u8> {
    ctx.data(|d| d.get_temp::<u8>(glass_id())).filter(|a| *a > 0)
}

/// Whether the title area is translucent in this context (see [`set_glass`]).
pub fn glass(ctx: &egui::Context) -> bool {
    glass_alpha(ctx).is_some()
}

/// Records the tint of the translucent title area, for [`Tokens::get`](super::Tokens::get):
/// `Some(opacity)` in percent when the preference is on and the window has a transparent surface
/// to show through, `None` when the title area is opaque.
pub fn set_glass(ctx: &egui::Context, opacity: Option<u8>) {
    let alpha = opacity.map_or(0, |p| {
        let p = u32::from(p.clamp(crate::GLASS_OPACITY_MIN, 100));
        // Never fully clear, and at 100 % fully opaque.
        ((p * 255 + 50) / 100) as u8
    });
    ctx.data_mut(|d| d.insert_temp(glass_id(), alpha));
}

/// The highlight of the item under the pointer in a macOS style menu or list, and of the keyboard
/// focus there: the system blue, the same in both themes.
pub const MAC_HIGHLIGHT: Color32 = Color32::from_rgb(0x00, 0x88, 0xFF);
/// Text on [`MAC_HIGHLIGHT`].
pub const ON_MAC_HIGHLIGHT: Color32 = Color32::WHITE;
/// The close button of the macOS style title bar, and its darker ring.
pub const MAC_CLOSE: Color32 = Color32::from_rgb(0xFF, 0x5F, 0x57);
pub const MAC_CLOSE_RING: Color32 = Color32::from_rgb(0xE0, 0x44, 0x3E);
/// The cross drawn on [`MAC_CLOSE`] while the pointer is over it.
pub const ON_MAC_CLOSE: Color32 = Color32::from_rgb(0x4D, 0x00, 0x00);

/// The font size of a dialog's title in the macOS style interface: a label's, not a heading's.
pub const MAC_DIALOG_TITLE: f32 = 13.5;

/// The style of a macOS style menu or pop-up list, on top of egui's menu style: roomy rows, and
/// the row under the pointer filled with [`MAC_HIGHLIGHT`] in a rounded bar.
pub fn mac_menu_style(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.button_padding = egui::vec2(9.0, 3.0);
    style.spacing.item_spacing = egui::vec2(6.0, 1.0);
    style.spacing.menu_margin = egui::Margin::same(5);
    let dark = style.visuals.dark_mode;
    let w = &mut style.visuals.widgets;
    let radius = CornerRadius::same(5);
    for state in [&mut w.hovered, &mut w.active, &mut w.open] {
        state.weak_bg_fill = MAC_HIGHLIGHT;
        state.bg_fill = MAC_HIGHLIGHT;
        state.bg_stroke = Stroke::NONE;
        state.fg_stroke = Stroke::new(1.0, ON_MAC_HIGHLIGHT);
        state.corner_radius = radius;
        state.expansion = 0.0;
    }
    w.inactive.corner_radius = radius;
    w.inactive.expansion = 0.0;
    w.noninteractive.bg_stroke = Stroke::new(1.0, if dark { Color32::from_white_alpha(22) } else { Color32::from_black_alpha(22) });
    // The chosen entry of a list is marked quietly; the highlight belongs to the pointer.
    style.visuals.selection.bg_fill = if dark { Color32::from_white_alpha(28) } else { Color32::from_black_alpha(20) };
    style.visuals.selection.stroke = Stroke::new(1.0, if dark { Color32::from_rgb(0xEE, 0xEE, 0xEE) } else { Color32::from_rgb(0x24, 0x24, 0x24) });
}

/// Over [`mac_menu_style`], for a list whose selected row is its highlighted one (it follows the
/// pointer and the arrow keys): the selection is drawn as a menu's highlighted item, in the
/// system blue with white text.
pub fn mac_highlight_selection(style: &mut egui::Style) {
    style.visuals.selection.bg_fill = MAC_HIGHLIGHT;
    style.visuals.selection.stroke = Stroke::new(1.0, ON_MAC_HIGHLIGHT);
}

/// `popup` as a macOS style menu when that interface is on in `ctx`; submenus follow it.
pub fn menu_popup<'a>(ctx: &egui::Context, popup: egui::Popup<'a>) -> egui::Popup<'a> {
    if mac_style(ctx) { popup.style(mac_menu_style) } else { popup }
}

/// `Ui::menu_button`, as a macOS style menu when that interface is on. A button inside a menu
/// is a submenu and follows its menu.
pub fn menu_button<'a, R>(
    ui: &mut egui::Ui,
    atoms: impl egui::IntoAtoms<'a>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    use egui::containers::menu::{MenuButton, MenuConfig, is_in_menu};
    if !mac_style(ui.ctx()) || is_in_menu(ui) {
        return ui.menu_button(atoms, add_contents);
    }
    let (response, inner) = MenuButton::new(atoms).config(MenuConfig::new().style(mac_menu_style)).ui(ui, add_contents);
    egui::InnerResponse::new(inner.map(|i| i.inner), response)
}

/// `combo` with a macOS style list when that interface is on in `ctx`.
pub fn combo_box<'a>(ctx: &egui::Context, combo: craft_ui::ComboBox<'a>) -> craft_ui::ComboBox<'a> {
    if mac_style(ctx) { combo.popup_style(egui::style::StyleModifier::from(mac_menu_style)) } else { combo }
}

/// The macOS style over visuals `v` of a theme: rounder controls and menus, a hairline around
/// pop-ups with a soft deep shadow, and the system blue for the text selection and focus ring.
pub(super) fn mac_visuals(v: &mut Visuals, t: &Tokens) {
    let hairline = if t.dark { Color32::from_white_alpha(38) } else { Color32::from_black_alpha(40) };
    v.window_fill = t.menu;
    v.window_stroke = Stroke::new(1.0, hairline);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(9);
    v.popup_shadow = egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if t.dark { 130 } else { 60 }) };
    v.window_shadow = egui::Shadow { offset: [0, 14], blur: 40, spread: 0, color: Color32::from_black_alpha(if t.dark { 150 } else { 70 }) };
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(6);
    }
    // The lines between the title bar, ribbon, panes and page: quiet, as hairlines are.
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    v.selection.bg_fill = if t.dark { Color32::from_rgb(0x1F, 0x4F, 0x80) } else { Color32::from_rgb(0xB5, 0xD7, 0xFF) };
    v.selection.stroke = Stroke::new(1.5, MAC_HIGHLIGHT);
}

/// An interface weight the San Francisco faces stand in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Weight {
    Regular,
    Medium,
    Semibold,
}

/// The San Francisco files for an interface weight, most preferred first: the text cut, then the
/// display cut and, for the regular weight, the variable font.
fn san_francisco_files(weight: Weight) -> &'static [&'static str] {
    match weight {
        Weight::Regular => &["SF-Pro-Text-Regular.otf", "SF-Pro-Display-Regular.otf", "SF-Pro.ttf"],
        Weight::Medium => &["SF-Pro-Text-Medium.otf", "SF-Pro-Display-Medium.otf"],
        Weight::Semibold => &["SF-Pro-Text-Semibold.otf", "SF-Pro-Text-Bold.otf", "SF-Pro-Display-Semibold.otf", "SF-Pro-Display-Bold.otf"],
    }
}

/// Where `files` are in the font folders `dirs` or one folder below them (packages and manual
/// installs keep a family in a folder of its own), in the order of `files`. WordCraft never ships
/// these faces: they are read only where the user installed them.
pub(super) fn installed_in(dirs: &[PathBuf], files: &[&str]) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        folders.push(dir.clone());
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        // A font folder holds a few dozen families; the cap is against a pathological one.
        let mut below: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).take(4096).collect();
        below.sort();
        folders.extend(below);
    }
    let mut found = Vec::new();
    for file in files {
        found.extend(folders.iter().map(|f| f.join(file)).filter(|p| p.is_file()));
    }
    found
}

/// The user's San Francisco files for an interface weight in the font folders `dirs`.
pub(super) fn san_francisco(weight: Weight, dirs: &[PathBuf]) -> Vec<PathBuf> {
    installed_in(dirs, san_francisco_files(weight))
}

/// A font file is read only up to this size: the San Francisco faces are a few megabytes.
const MAX_FONT_BYTES: u64 = 32 << 20;

fn read_font(path: &Path) -> Option<Arc<FontData>> {
    let size = std::fs::metadata(path).ok()?.len();
    if size == 0 || size > MAX_FONT_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    Some(Arc::new(FontData::from_owned(bytes)))
}

/// The user's San Francisco faces (regular, medium, semibold), read once: every window shares
/// them, and a face installed while the app runs shows after a restart.
fn san_francisco_faces() -> &'static [Option<Arc<FontData>>; 3] {
    static FACES: OnceLock<[Option<Arc<FontData>>; 3]> = OnceLock::new();
    FACES.get_or_init(|| {
        let dirs = wordcraft_fonts::system_font_dirs();
        [Weight::Regular, Weight::Medium, Weight::Semibold].map(|w| san_francisco(w, &dirs).iter().find_map(|p| read_font(p)))
    })
}

/// Leads the interface families of `fonts` with `faces` (regular, medium, semibold), where the
/// user has them; the embedded faces stay behind them as the fallback. A missing medium borrows
/// the regular face; a missing regular or semibold leaves that family as it was.
pub(super) fn lead_with(fonts: &mut FontDefinitions, faces: &[Option<Arc<FontData>>; 3]) {
    let [regular, medium, semibold] = faces;
    let lead = |fonts: &mut FontDefinitions, name: &str, data: &Arc<FontData>, family: FontFamily| {
        fonts.font_data.insert(name.into(), data.clone());
        if let Some(v) = fonts.families.get_mut(&family) {
            v.insert(0, name.into());
        }
    };
    if let Some(data) = regular {
        lead(fonts, "SF Pro", data, FontFamily::Proportional);
    }
    if let Some(data) = medium.as_ref().or(regular.as_ref()) {
        lead(fonts, "SF Pro Medium", data, FontFamily::Name("medium".into()));
    }
    if let Some(data) = semibold {
        lead(fonts, "SF Pro Semibold", data, FontFamily::Name("semibold".into()));
    }
}

/// Sets the interface in the San Francisco faces the user installed (the macOS style interface).
/// The document's text is not touched: pages are drawn with the document fonts.
pub(super) fn add_san_francisco(fonts: &mut FontDefinitions) {
    lead_with(fonts, san_francisco_faces());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn san_francisco_is_found_where_the_user_installed_it() {
        let dir = std::env::temp_dir().join(format!("wordcraft-sf-fonts-{}", std::process::id()));
        let family = dir.join("apple-sf-pro");
        std::fs::create_dir_all(&family).unwrap();
        for file in ["SF-Pro-Text-Regular.otf", "SF-Pro-Text-Bold.otf", "SF-Pro-Text-Semibold.otf", "SF-Pro.ttf", "SF-Pro-Display-Medium.otf"] {
            std::fs::write(family.join(file), b"font").unwrap();
        }
        let dirs = [dir.clone(), dir.join("missing")];
        let names =
            |w: Weight| -> Vec<String> { san_francisco(w, &dirs).iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect() };
        // The text cut leads; the variable font is the regular weight's last resort.
        assert_eq!(names(Weight::Regular), ["SF-Pro-Text-Regular.otf", "SF-Pro.ttf"]);
        assert_eq!(names(Weight::Medium), ["SF-Pro-Display-Medium.otf"]);
        assert_eq!(names(Weight::Semibold), ["SF-Pro-Text-Semibold.otf", "SF-Pro-Text-Bold.otf"]);
        assert!(san_francisco(Weight::Regular, &[]).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_faces_lead_the_interface_families_and_the_embedded_ones_stay_behind() {
        let face = |b: &'static [u8]| Some(Arc::new(FontData::from_static(b)));
        let plain = super::super::font_definitions(false, false);
        let mut fonts = plain.clone();
        lead_with(&mut fonts, &[face(b"r"), None, face(b"s")]);
        let family = |f: &FontDefinitions, fam: FontFamily| f.families.get(&fam).cloned().unwrap_or_default();
        let (prop, medium, semibold) = (FontFamily::Proportional, FontFamily::Name("medium".into()), FontFamily::Name("semibold".into()));
        assert_eq!(family(&fonts, prop.clone())[0], "SF Pro");
        assert_eq!(family(&fonts, prop.clone())[1..], family(&plain, prop)[..]);
        // No medium installed: the regular face stands in, ahead of the embedded medium.
        assert_eq!(family(&fonts, medium.clone())[0], "SF Pro Medium");
        assert_eq!(family(&fonts, medium.clone())[1..], family(&plain, medium)[..]);
        assert_eq!(family(&fonts, semibold.clone())[0], "SF Pro Semibold");
        // The monospace family is not an interface text family.
        assert_eq!(family(&fonts, FontFamily::Monospace), family(&plain, FontFamily::Monospace));
        // Nothing installed: the definitions are untouched.
        let mut none = plain.clone();
        lead_with(&mut none, &[None, None, None]);
        assert_eq!(none.families, plain.families);
    }

    #[test]
    fn the_glass_tint_is_clamped_and_off_is_opaque() {
        let ctx = egui::Context::default();
        assert_eq!(glass_alpha(&ctx), None);
        set_glass(&ctx, Some(90));
        assert_eq!(glass_alpha(&ctx), Some(230));
        set_glass(&ctx, Some(100));
        assert_eq!(glass_alpha(&ctx), Some(255));
        set_glass(&ctx, Some(1));
        assert_eq!(glass_alpha(&ctx), Some(102), "never below the minimum opacity");
        set_glass(&ctx, None);
        assert!(!glass(&ctx));
    }
}
