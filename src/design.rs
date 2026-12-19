use eframe::egui::{self, Color32, FontId, RichText, Stroke, TextStyle};

pub const INK: Color32 = Color32::from_rgb(26, 32, 44);
pub const MUTED: Color32 = Color32::from_rgb(81, 93, 110);
pub const PAPER: Color32 = Color32::from_rgb(240, 243, 248);
pub const LINE: Color32 = Color32::from_rgb(220, 226, 233);
pub const BLUE: Color32 = Color32::from_rgb(36, 87, 197);
pub const GREEN: Color32 = Color32::from_rgb(23, 99, 61);
pub const NAV: Color32 = Color32::from_rgb(22, 29, 43);
pub const NAV_MUTED: Color32 = Color32::from_rgb(170, 184, 205);
pub const RED: Color32 = Color32::from_rgb(158, 45, 45);

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut medium = egui::FontFamily::Proportional;
    if let Some(windows) = std::env::var_os("SystemRoot") {
        let root = std::path::PathBuf::from(windows).join("Fonts");
        for (name, filename) in [("Segoe UI", "segoeui.ttf"), ("Segoe UI Semibold", "seguisb.ttf")] {
            if let Ok(data) = std::fs::read(root.join(filename)) {
                fonts.font_data.insert(name.into(), egui::FontData::from_owned(data).into());
                if filename == "segoeui.ttf" {
                    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, name.into());
                } else {
                    medium = egui::FontFamily::Name("Kirim Medium".into());
                    let mut family = vec![name.into()];
                    family.extend(fonts.families.get(&egui::FontFamily::Proportional).into_iter().flatten().cloned());
                    fonts.families.insert(medium.clone(), family);
                }
            }
        }
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.widgets.noninteractive.fg_stroke.color = INK;
    style.visuals.panel_fill = PAPER;
    style.visuals.window_fill = Color32::WHITE;
    style.visuals.window_stroke = Stroke::new(1.0, LINE);
    style.visuals.selection.bg_fill = Color32::from_rgb(195, 214, 255);
    style.visuals.hyperlink_color = BLUE;
    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size.y = 36.0;
    style.spacing.combo_width = 145.0;
    style.visuals.widgets.inactive.bg_fill = Color32::WHITE;
    style.visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    style.visuals.widgets.hovered.bg_fill = PAPER;
    style.visuals.widgets.hovered.weak_bg_fill = PAPER;
    for (key, size) in [(TextStyle::Body, 14.0), (TextStyle::Button, 14.0), (TextStyle::Heading, 18.0), (TextStyle::Small, 12.0)] {
        let family = if matches!(key, TextStyle::Heading | TextStyle::Button) { medium.clone() } else { egui::FontFamily::Proportional };
        style.text_styles.insert(key, FontId::new(size, family));
    }
    style.text_styles.insert(TextStyle::Name("Page title".into()), FontId::new(37.0, medium));
    ctx.set_style(style);
}

pub fn card() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(10).inner_margin(20)
}

pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE))
        .fill(BLUE).stroke(Stroke::NONE).min_size(egui::vec2(0.0, 42.0))
}

pub fn muted(ui: &mut egui::Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(MUTED));
}

pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32, fill: Color32) {
    egui::Frame::new().inner_margin(egui::Margin::symmetric(9, 4)).fill(fill).corner_radius(5)
        .show(ui, |ui| { ui.label(RichText::new(text).size(12.0).strong().color(color)); });
}

pub fn icon(ui: &mut egui::Ui, kind: usize) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let point = |x: f32, y: f32| c + egui::vec2(x, y);
    let white = Color32::WHITE;
    match kind {
        0 => {
            p.rect_filled(rect, 8, Color32::from_rgb(255, 237, 237));
            p.rect_filled(egui::Rect::from_center_size(c, egui::vec2(24.0, 16.0)), 5, Color32::from_rgb(221, 35, 44));
            p.add(egui::Shape::convex_polygon(vec![point(-3.0, -4.0), point(4.0, 0.0), point(-3.0, 4.0)], white, Stroke::NONE));
        }
        1 => {
            p.rect_filled(rect, 8, Color32::from_rgb(33, 36, 47));
            p.circle_stroke(point(-4.0, 5.0), 4.0, Stroke::new(2.5, white));
            p.line_segment([point(0.0, 5.0), point(0.0, -9.0)], Stroke::new(2.5, white));
            p.add(egui::Shape::line(vec![point(0.0, -9.0), point(3.0, -5.0), point(7.0, -4.0)], Stroke::new(2.5, white)));
        }
        _ => {
            p.rect_filled(rect, 9, BLUE);
            p.add(egui::Shape::convex_polygon(vec![point(-11.0, -1.0), point(10.0, -9.0),
                point(6.0, 11.0), point(0.0, 4.0), point(5.0, -4.0), point(-4.0, 2.0)],
                white, Stroke::NONE));
        }
    }
}

pub fn file_mark(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    p.rect_filled(rect, 12, Color32::from_rgb(231, 239, 255));
    let line = Stroke::new(2.0, BLUE);
    p.add(egui::Shape::closed_line(vec![c + egui::vec2(-9.0, -13.0), c + egui::vec2(4.0, -13.0),
        c + egui::vec2(10.0, -7.0), c + egui::vec2(10.0, 13.0), c + egui::vec2(-9.0, 13.0)], line));
    p.add(egui::Shape::convex_polygon(vec![c + egui::vec2(-3.0, -3.0), c + egui::vec2(4.0, 1.0),
        c + egui::vec2(-3.0, 5.0)], BLUE, Stroke::NONE));
}


pub fn nav_item(ui: &mut egui::Ui, label: &str, kind: usize, active: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
    let p = ui.painter();
    if active || response.hovered() || response.has_focus() {
        p.rect_filled(rect, 6, if active { Color32::from_rgb(46, 60, 83) } else { Color32::from_rgb(33, 44, 62) });
    }
    let color = if active || response.hovered() { Color32::WHITE } else { NAV_MUTED };
    let origin = egui::pos2(rect.left() + 23.0, rect.center().y);
    let point = |x: f32, y: f32| origin + egui::vec2(x, y);
    let stroke = Stroke::new(1.55, color);
    match kind {
        0 => {
            p.add(egui::Shape::line(vec![point(-5.0, -2.0), point(0.0, -7.0), point(5.0, -2.0)], stroke));
            p.line_segment([point(0.0, -7.0), point(0.0, 4.0)], stroke);
            p.add(egui::Shape::line(vec![point(-8.0, 2.0), point(-8.0, 7.0), point(8.0, 7.0), point(8.0, 2.0)], stroke));
        }
        1 => {
            p.circle_stroke(point(0.0, -4.0), 3.0, stroke);
            p.add(egui::Shape::line(vec![point(-7.0, 7.0), point(-6.0, 3.0),
                point(6.0, 3.0), point(7.0, 7.0)], stroke));
        }
        _ => {
            p.add(egui::Shape::line(vec![point(-7.0, 0.0), point(-5.0, -5.0), point(0.0, -7.0),
                point(5.0, -5.0), point(7.0, -1.0), point(4.0, -1.0)], stroke));
            p.add(egui::Shape::line(vec![point(7.0, 1.0), point(5.0, 5.0), point(0.0, 7.0),
                point(-5.0, 5.0), point(-7.0, 1.0), point(-4.0, 1.0)], stroke));
        }
    }
    p.text(egui::pos2(rect.left() + 45.0, rect.center().y), egui::Align2::LEFT_CENTER,
        label, egui::TextStyle::Button.resolve(ui.style()), color);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response.clicked()
}

pub fn title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).text_style(TextStyle::Name("Page title".into())).color(INK));
}
