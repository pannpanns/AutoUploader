use eframe::egui::{self, Color32, FontId, RichText, Stroke, TextStyle};

pub const INK: Color32 = Color32::from_rgb(26, 32, 44);
pub const MUTED: Color32 = Color32::from_rgb(81, 93, 110);
pub const PAPER: Color32 = Color32::from_rgb(245, 247, 250);
pub const LINE: Color32 = Color32::from_rgb(220, 226, 233);
pub const BLUE: Color32 = Color32::from_rgb(36, 87, 197);
pub const GREEN: Color32 = Color32::from_rgb(23, 99, 61);
pub const RED: Color32 = Color32::from_rgb(158, 45, 45);

pub fn install(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::light();
    style.visuals.override_text_color = Some(INK);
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
        style.text_styles.insert(key, FontId::proportional(size));
    }
    ctx.set_style(style);
}

pub fn card() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).corner_radius(10).inner_margin(20)
}

pub fn toolbar() -> egui::Frame {
    egui::Frame::new().fill(Color32::WHITE).stroke(Stroke::new(1.0, LINE)).inner_margin(egui::Margin::symmetric(30, 13))
}

pub fn primary(text: &str) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(BLUE).stroke(Stroke::NONE).min_size(egui::vec2(0.0, 40.0))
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
