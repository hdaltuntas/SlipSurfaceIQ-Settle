//! Nordic Dark theme, embedded DejaVu typography, SVG rasterization, and reusable UI widgets.

use std::sync::Arc;

use egui::{
    Color32, ColorImage, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    IconData, Margin, RichText, Stroke, Theme, Ui, Vec2, Visuals,
};

pub const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
pub const FONT_BOLD_BYTES: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf");
pub const FONT_MONO_BYTES: &[u8] = include_bytes!("../../assets/fonts/DejaVuSansMono.ttf");

pub const APP_ICON_SVG: &[u8] = include_bytes!("../../assets/icons/app_icon.svg");
pub const SYMBOL_SVG: &[u8] = include_bytes!("../../assets/icons/symbol.svg");
pub const SETTLE_SVG: &[u8] = include_bytes!("../../assets/icons/settle.svg");

// ── Nordic Dark Palette ──────────────────────────────────────────────────────
pub const BG_CANVAS: Color32 = Color32::from_rgb(0x2B, 0x30, 0x3B);
pub const BG_PANEL: Color32 = Color32::from_rgb(0x30, 0x37, 0x44);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x36, 0x3E, 0x4D);
pub const BG_RAISED: Color32 = Color32::from_rgb(0x41, 0x4B, 0x5D);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x26, 0x2D, 0x39);
pub const BORDER: Color32 = Color32::from_rgb(0x58, 0x66, 0x76);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x46, 0x52, 0x63);
pub const SELECTED_BG: Color32 = Color32::from_rgb(0x38, 0x59, 0x60);

pub const ACCENT: Color32 = Color32::from_rgb(0x8F, 0xC9, 0xC3);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xA9, 0xDE, 0xDA);
pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0x17, 0x29, 0x2E);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xED, 0xF1, 0xF7);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xC2, 0xCC, 0xD9);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x9A, 0xA8, 0xB8);

pub const OK: Color32 = Color32::from_rgb(0xA3, 0xBE, 0x8C);
pub const WARN: Color32 = Color32::from_rgb(0xEB, 0xCB, 0x8B);
pub const BAD: Color32 = Color32::from_rgb(0xE6, 0x94, 0x9D);

// ── Engineering Plot Colors ──────────────────────────────────────────────────
pub const COLOR_IMM: Color32 = Color32::from_rgb(0x88, 0xC0, 0xD0);
pub const COLOR_CONS: Color32 = Color32::from_rgb(0x8F, 0xC9, 0xC3);
pub const COLOR_SEC: Color32 = Color32::from_rgb(0xEB, 0xCB, 0x8B);
pub const COLOR_TOTAL: Color32 = Color32::from_rgb(0xED, 0xF1, 0xF7);
pub const COLOR_ALLOW: Color32 = BAD;
pub const COLOR_WATER: Color32 = Color32::from_rgb(0x7F, 0xB4, 0xCA);
pub const COLOR_SIGMA_EFF: Color32 = Color32::from_rgb(0x81, 0xA1, 0xC1);
pub const COLOR_SIGMA_P: Color32 = Color32::from_rgb(0xB4, 0x8E, 0xAD);
pub const COLOR_IZ: Color32 = Color32::from_rgb(0xD0, 0x87, 0x70);

pub const SERIES_PALETTE: [Color32; 8] = [
    ACCENT,
    WARN,
    BAD,
    OK,
    Color32::from_rgb(0x88, 0xC0, 0xD0),
    Color32::from_rgb(0xB4, 0x8E, 0xAD),
    Color32::from_rgb(0xD0, 0x87, 0x70),
    Color32::from_rgb(0x81, 0xA1, 0xC1),
];

pub const FILL_GRANULAR: Color32 = Color32::from_rgba_premultiplied(44, 42, 34, 90);
pub const FILL_COHESIVE: Color32 = Color32::from_rgba_premultiplied(36, 46, 58, 100);
pub const FILL_FOUNDATION: Color32 = Color32::from_rgba_premultiplied(143, 201, 195, 110);
pub const FILL_EMBANKMENT: Color32 = Color32::from_rgba_premultiplied(235, 203, 139, 95);

pub fn bold_family() -> FontFamily {
    FontFamily::Name("bold".into())
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, bold_family())
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Configure embedded DejaVu fonts, image loaders, and Nordic Dark style on an `egui::Context`.
pub fn configure_context(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "dejavu_sans".to_owned(),
        Arc::new(FontData::from_static(FONT_REGULAR_BYTES)),
    );
    fonts.font_data.insert(
        "dejavu_bold".to_owned(),
        Arc::new(FontData::from_static(FONT_BOLD_BYTES)),
    );
    fonts.font_data.insert(
        "dejavu_mono".to_owned(),
        Arc::new(FontData::from_static(FONT_MONO_BYTES)),
    );

    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "dejavu_sans".to_owned());
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, "dejavu_mono".to_owned());
    fonts.families.insert(
        bold_family(),
        vec!["dejavu_bold".to_owned(), "dejavu_sans".to_owned()],
    );
    ctx.set_fonts(fonts);

    egui_extras::install_image_loaders(ctx);

    ctx.set_theme(Theme::Dark);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = None;
    visuals.panel_fill = BG_PANEL;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = CornerRadius::same(8);
    visuals.menu_corner_radius = CornerRadius::same(6);
    visuals.selection.bg_fill = SELECTED_BG;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    visuals.hyperlink_color = ACCENT;
    visuals.warn_fg_color = WARN;
    visuals.error_fg_color = BAD;
    visuals.grid.striped = true;
    visuals.grid.stripe_fill = Some(Color32::from_rgb(0x32, 0x3A, 0x49));
    visuals.table.striped = true;
    visuals.table.stripe_fill = Some(Color32::from_rgb(0x32, 0x3A, 0x49));

    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(5);

    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(5);

    visuals.widgets.hovered.bg_fill = BG_RAISED;
    visuals.widgets.hovered.weak_bg_fill = BG_RAISED;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(5);

    visuals.widgets.active.bg_fill = SELECTED_BG;
    visuals.widgets.active.weak_bg_fill = SELECTED_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT_HOVER);
    visuals.widgets.active.fg_stroke = Stroke::new(2.0, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(5);

    visuals.widgets.open.bg_fill = BG_RAISED;
    visuals.widgets.open.weak_bg_fill = BG_RAISED;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, ACCENT);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.open.corner_radius = CornerRadius::same(5);

    ctx.style_mut_of(Theme::Dark, |style| {
        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(8.0, 6.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.window_margin = Margin::same(12);
        style.spacing.interact_size.y = 24.0;
    });
}

/// Synchronously rasterize an SVG byte slice to an `egui::ColorImage`.
pub fn rasterize_svg(svg_bytes: &[u8], width: u32, height: u32) -> Option<ColorImage> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(svg_bytes, &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    let size = tree.size();
    let sx = (width as f32) / size.width().max(1.0);
    let sy = (height as f32) / size.height().max(1.0);
    let scale = sx.min(sy);
    let dx = ((width as f32) - size.width() * scale) * 0.5;
    let dy = ((height as f32) - size.height() * scale) * 0.5;
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(dx, dy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some(ColorImage::from_rgba_premultiplied(
        [width as usize, height as usize],
        pixmap.data(),
    ))
}

/// Build the desktop window icon from `assets/icons/app_icon.svg`.
pub fn app_icon_data() -> Option<IconData> {
    let width = 128u32;
    let height = 128u32;
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(APP_ICON_SVG, &opt).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    let size = tree.size();
    let sx = (width as f32) / size.width().max(1.0);
    let sy = (height as f32) / size.height().max(1.0);
    let scale = sx.min(sy);
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for p in pixmap.pixels() {
        let c = p.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some(IconData {
        rgba,
        width,
        height,
    })
}

/// Styled card frame for grouped parameter sections and result blocks.
pub fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(12, 10))
}

pub fn section_card<R>(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame()
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if !title.is_empty() {
                ui.label(RichText::new(title).font(bold_font(13.0)).color(ACCENT));
                ui.add_space(4.0);
            }
            add_contents(ui)
        })
        .inner
}

/// High-contrast Nordic teal primary action button.
pub fn accent_button(ui: &mut Ui, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .font(bold_font(12.5))
            .color(ACCENT_TEXT),
    )
    .fill(ACCENT)
    .stroke(Stroke::new(1.0, ACCENT_HOVER))
    .corner_radius(CornerRadius::same(5));
    ui.add(btn)
}

/// Subtle secondary action button.
pub fn secondary_button(ui: &mut Ui, label: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).size(12.0).color(TEXT_PRIMARY))
        .fill(BG_RAISED)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(5));
    ui.add(btn)
}

/// Segmented tab/chip toggle button.
pub fn tab_chip(ui: &mut Ui, selected: bool, label: &str) -> egui::Response {
    let (fill, stroke, text_color) = if selected {
        (SELECTED_BG, Stroke::new(1.0, ACCENT), ACCENT_HOVER)
    } else {
        (BG_INPUT, Stroke::new(1.0, BORDER_SUBTLE), TEXT_SECONDARY)
    };
    let text = if selected {
        RichText::new(label).font(bold_font(12.0)).color(text_color)
    } else {
        RichText::new(label).size(12.0).color(text_color)
    };
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(5)),
    )
}
