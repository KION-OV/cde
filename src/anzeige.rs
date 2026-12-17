//! Wiederverwendbare Anzeigeelemente. Maße der Arbeitsfläche bleiben relativ.
use crate::design::*;
use eframe::egui::*;
pub fn zahl(x: f64, stellen: usize) -> String {
    let s = format!("{x:.stellen$}");
    let (a, b) = s.split_once('.').unwrap_or((&s, ""));
    let mut v = if a.starts_with('-') {
        "−".to_owned()
    } else {
        String::new()
    };
    let a = a.trim_start_matches('-');
    for (i, c) in a.chars().enumerate() {
        if i > 0 && (a.len() - i) % 3 == 0 {
            v.push('.')
        }
        v.push(c)
    }
    if !b.is_empty() {
        v.push(',');
        v.push_str(b)
    }
    v
}
pub fn werte(ui: &mut Ui, values: &[(&str, String)]) {
    let cols = if ui.available_width() < 480. {
        2
    } else {
        values.len().min(4)
    };
    let w = (ui.available_width() - 8. * (cols as f32 - 1.)) / cols as f32;
    for row in values.chunks(cols.max(1)) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 8.;
            for (name, value) in row {
                Frame::new()
                    .fill(PAPER)
                    .corner_radius(9)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width((w - 24.).max(40.));
                            ui.spacing_mut().item_spacing.y = 4.;
                            ui.add(Label::new(txt(*name)).wrap());
                            ui.add(
                                Label::new(bold(value, if w < 150. { 15. } else { 18. })).wrap(),
                            );
                        });
                    });
            }
        });
    }
    ui.add_space(5.);
}
pub fn textzeile(ui: &mut Ui, label: &str, value: &str) {
    let w = ui.available_width();
    ui.horizontal_top(|ui| {
        ui.allocate_ui(vec2((w * 0.42).min(160.), 17.), |ui| {
            ui.label(RichText::new(label).size(13.).color(SUB));
        });
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            ui.add(Label::new(bold(value, 13.)).wrap());
        });
    });
    ui.add_space(2.);
}
pub fn band(ui: &mut Ui, t: &str) {
    ui.add_space(3.);
    ui.label(bold(t, 15.));
    ui.add_space(2.);
}
pub fn tafel(ui: &mut Ui, headers: &[&str], rows: &[Vec<String>], auswahl: &mut usize) {
    ScrollArea::horizontal()
        .id_salt(("tafel", headers))
        .show(ui, |ui| {
            let w = ui.available_width().max(430.);
            let col = (w - 20.) / headers.len() as f32;
            for i in 0..=rows.len() {
                let selected = i > 0 && i == *auswahl + 1;
                let (r, response) = ui.allocate_exact_size(
                    vec2(w, if i == 0 { 32. } else { 42. }),
                    if i == 0 {
                        Sense::hover()
                    } else {
                        Sense::click()
                    },
                );
                let p = ui.painter();
                if selected || i == 0 || response.hovered() {
                    p.rect_filled(r, 5, if selected { SOFT } else { PAPER });
                }
                p.line_segment(
                    [r.left_bottom(), r.right_bottom()],
                    Stroke::new(1_f32, EDGE),
                );
                for (j, h) in headers.iter().enumerate() {
                    let s = if i == 0 { *h } else { rows[i - 1][j].as_str() };
                    let anchor = r.left_center() + vec2(10. + j as f32 * col, 0.);
                    let font = if i == 0 || selected {
                        sem(12.5)
                    } else {
                        FontId::proportional(13.5)
                    };
                    let color = if i == 0 {
                        SUB
                    } else if selected {
                        TEAL
                    } else {
                        INK
                    };
                    let mut job =
                        eframe::egui::text::LayoutJob::simple_singleline(s.into(), font, color);
                    job.wrap.max_width = col - 8.;
                    job.wrap.max_rows = 1;
                    job.wrap.break_anywhere = true;
                    let g = p.layout_job(job);
                    p.galley(anchor - vec2(0., g.size().y * 0.5), g, color);
                }
                if i > 0 {
                    let tooltip = rows[i - 1].join(" · ");
                    if access(response, &tooltip, Some(selected))
                        .on_hover_text(tooltip)
                        .clicked()
                    {
                        *auswahl = i - 1
                    }
                }
            }
            ui.set_min_width(w);
        });
}
pub fn flaeche(ui: &mut Ui, h: f32, dark: bool) -> (Painter, Rect, Response) {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click_and_drag());
    let p = ui.painter_at(r);
    p.rect_filled(r, 9, if dark { NAVY } else { PAPER });
    (p, r.shrink(12.), resp)
}
pub fn flaechenhoehe(ui: &Ui) -> f32 {
    (ui.ctx().screen_rect().height() - 536.).clamp(218., 480.)
}
