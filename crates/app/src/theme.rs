use std::sync::Arc;

use eframe::egui::{self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText, Stroke};

// Same palette as the web app's tokens.css.
pub const BG: Color32 = Color32::from_rgb(0xff, 0xfd, 0xf5);
pub const SURFACE: Color32 = Color32::WHITE;
pub const INK: Color32 = Color32::from_rgb(0x17, 0x17, 0x1c); // outlines, shadows, text
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x5c, 0x5c, 0x68);
pub const HOVER: Color32 = Color32::from_rgb(0xf1, 0xee, 0xe2);
pub const GRID: Color32 = Color32::from_rgb(0x6f, 0x6a, 0x58);

// each accent has one meaning
pub const ACTION: Color32 = Color32::from_rgb(0xff, 0xd2, 0x3f); // main buttons and whatever is selected; always with ink text
pub const BODY: Color32 = Color32::from_rgb(0x88, 0xd4, 0x98); // bodies in the simulation
pub const DRAFT: Color32 = Color32::from_rgb(0x1f, 0x6f, 0xb2); // the body being set up

pub const ERROR: Color32 = Color32::from_rgb(0xb3, 0x26, 0x1e);
pub const WARN: Color32 = Color32::from_rgb(0x8a, 0x4b, 0x00);

pub const LINE: Stroke = Stroke { width: 2.0, color: INK };
pub const RADIUS: u8 = 14;
pub const RADIUS_SM: u8 = 8;
pub const PILL: u8 = 255;
pub const EDGE: f32 = 16.0; // distance of floating UI from the window edge
pub const PANEL_W: f32 = 264.0;

pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

// Bold text in the heading font.
pub fn bold(text: &str, size: f32) -> RichText {
    RichText::new(text).size(size).variation("wght", 700.0).color(INK)
}

// Space Grotesk for everything but numbers; egui's own fonts fill in missing glyphs.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let data = FontData::from_static(include_bytes!("../assets/SpaceGrotesk.ttf"))
        .tweak(FontTweak { coords: egui::epaint::text::VariationCoords::new([("wght", 500.0)]), ..Default::default() });
    fonts.font_data.insert("space-grotesk".to_owned(), Arc::new(data));
    fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "space-grotesk".to_owned());
    fonts
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Light); // don't follow the system's dark mode
    ctx.set_visuals(egui::Visuals::light());
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.interact_size.y = 24.0;

        let v = &mut style.visuals;
        v.panel_fill = BG;
        v.window_fill = SURFACE;
        v.extreme_bg_color = SURFACE;
        v.override_text_color = Some(INK);
        v.selection.bg_fill = ACTION;
        v.selection.stroke = Stroke::new(1.0, INK);
        v.text_cursor.stroke = Stroke::new(1.5, INK);
        v.window_stroke = LINE;
        v.menu_corner_radius = CornerRadius::same(RADIUS_SM);
        v.popup_shadow = egui::Shadow::NONE;

        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(4);
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.0, INK);
            w.weak_bg_fill = HOVER;
            w.bg_fill = HOVER;
        }
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    });
}
