use eframe::egui::{
    self, Align, Button, Color32, CornerRadius, CursorIcon, Frame, Key, Layout, Margin, Painter, Pos2, Rect, Response,
    RichText, Role, Sense, Shape, Stroke, StrokeKind, TextEdit, TextStyle, Ui, Vec2, WidgetInfo, WidgetText, vec2,
};

use crate::theme::*;
use crate::units::{Unit, UnitGroup, UnitPrefs, from_display, num_text, to_display, to_precision};

// Heading at the top of a panel section.
pub fn section_title(ui: &mut Ui, text: &str) {
    ui.label(bold(text, 16.0));
}

fn tag(text: &str) -> RichText {
    RichText::new(text).font(mono(11.0)).color(TEXT_DIM)
}

// Connected line through points given relative to `origin`, for the icons.
fn polyline(p: &Painter, origin: Pos2, points: &[(f32, f32)], width: f32, color: Color32) {
    let points = points.iter().map(|&(x, y)| origin + vec2(x, y)).collect();
    p.add(Shape::line(points, Stroke::new(width, color)));
}

fn focus_ring(ui: &Ui, rect: Rect, radius: u8) {
    ui.painter().rect_stroke(rect.expand(1.0), radius + 1, Stroke::new(3.0, DRAFT), StrokeKind::Outside);
}

// Outlined button with a hard shadow: lifts a little on hover, and is pushed
// into its shadow while pressed. `paint` draws the content on the face.
fn raised_button(ui: &mut Ui, name: &str, size: Vec2, fill: Color32, paint: impl FnOnce(&Painter, Rect)) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));

    let (shift, lifted) = if resp.is_pointer_button_down_on() {
        (3.0, false)
    } else if resp.hovered() {
        (-1.0, true)
    } else {
        (0.0, true)
    };
    let face = rect.translate(Vec2::splat(shift));
    if lifted {
        ui.painter().rect_filled(rect.translate(Vec2::splat(3.0)), RADIUS_SM, INK);
    }
    ui.painter().rect(face, RADIUS_SM, fill, LINE, StrokeKind::Inside);
    paint(ui.painter(), face);
    if resp.has_focus() {
        focus_ring(ui, face, RADIUS_SM);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn text_button(ui: &mut Ui, text: &str, width: f32, fill: Color32) -> Response {
    let label = WidgetText::from(bold(text, 14.0)).into_galley(ui, None, width, TextStyle::Button);
    raised_button(ui, text, vec2(width, 36.0), fill, |p, face| {
        p.galley(face.center() - label.size() / 2.0, label, INK);
    })
}

pub fn primary_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    text_button(ui, text, width, ACTION)
}

pub fn secondary_button(ui: &mut Ui, text: &str, width: f32) -> Response {
    text_button(ui, text, width, SURFACE)
}

pub fn play_button(ui: &mut Ui, running: bool) -> Response {
    let name = if running { "Pause" } else { "Play" };
    raised_button(ui, name, vec2(40.0, 40.0), ACTION, |p, face| {
        let c = face.center();
        if running {
            polyline(p, c, &[(-3.5, -6.0), (-3.5, 6.0)], 3.0, INK);
            polyline(p, c, &[(3.5, -6.0), (3.5, 6.0)], 3.0, INK);
        } else {
            let points = [(-4.0, -6.0), (-4.0, 6.0), (6.0, 0.0)].map(|(x, y)| c + vec2(x, y));
            p.add(Shape::closed_line(points.to_vec(), Stroke::new(2.5, INK)));
        }
    })
    .on_hover_text(name)
}

#[derive(Clone, Copy)]
pub enum FieldUnit {
    Group(UnitGroup), // a picker; the value is always in the stored unit
    Fixed(&'static str),
}

#[derive(Default)]
pub struct FieldOut {
    pub value: Option<f64>, // set when a new valid value was committed
    pub submitted: bool,    // committed with Enter
}

// Number input laid out as [label | value | unit] in one box.
// While focused, it holds free text that isn't parsed, so half-typed numbers
// like "0.00" or "1e" are left alone. It's only parsed and applied on Enter
// or when focus leaves; anything invalid snaps back to the last value.
pub fn field(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    unit: FieldUnit,
    value: f64,
    min: Option<f64>,
    prefs: &mut UnitPrefs,
) -> FieldOut {
    let te_id = ui.make_persistent_id(("field", id_salt));
    let focused = ui.memory(|m| m.has_focus(te_id));
    let u = match unit {
        FieldUnit::Group(g) => prefs.unit_of(g),
        FieldUnit::Fixed(_) => Unit { label: "", factor: 1.0 },
    };
    let shown = num_text(to_display(value, u));
    let mut out = FieldOut::default();

    let boxed = Frame::new()
        .fill(SURFACE)
        .stroke(LINE)
        .corner_radius(RADIUS_SM)
        .inner_margin(Margin { left: 8, right: 6, top: 0, bottom: 0 })
        .show(ui, |ui| {
            ui.set_height(28.0);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(tag(label));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    match unit {
                        FieldUnit::Group(g) => unit_picker(ui, id_salt, g, prefs),
                        FieldUnit::Fixed(t) => {
                            ui.label(tag(t));
                        }
                    }

                    let mut text = if focused {
                        ui.data(|d| d.get_temp::<String>(te_id)).unwrap_or_else(|| shown.clone())
                    } else {
                        shown.clone()
                    };
                    let resp = ui.add(
                        TextEdit::singleline(&mut text)
                            .id(te_id)
                            .frame(Frame::NONE)
                            .font(mono(12.0))
                            .align(egui::Align2::RIGHT_CENTER)
                            .margin(Margin::ZERO)
                            .desired_width(ui.available_width()),
                    );
                    if resp.has_focus() {
                        ui.data_mut(|d| d.insert_temp(te_id, text.clone()));
                    }
                    if resp.lost_focus() {
                        ui.data_mut(|d| d.remove::<String>(te_id));
                        let raw = text.trim();
                        if let Ok(n) = raw.parse::<f64>()
                            && n.is_finite()
                            && min.is_none_or(|m| n >= m)
                        {
                            out.value = Some(from_display(n, u));
                        }
                        out.submitted = ui.input(|i| i.key_pressed(Key::Enter));
                    }
                });
            });
        });
    if focused {
        focus_ring(ui, boxed.response.rect, RADIUS_SM);
    }
    out
}

// Unit picker: looks like the plain unit tag, opens a list of the group's units.
fn unit_picker(ui: &mut Ui, id_salt: &str, g: UnitGroup, prefs: &mut UnitPrefs) {
    let mut sel = prefs.label(g);
    let button = Button::new(tag(&format!("{sel}   "))).frame_when_inactive(false).corner_radius(4);
    let resp = ui
        .push_id(("unit", id_salt), |ui| {
            ui.spacing_mut().button_padding = vec2(2.0, 1.0);
            ui.add(button)
        })
        .inner;
    // the caret, in the space left after the label
    polyline(ui.painter(), resp.rect.right_center(), &[(-10.0, -1.5), (-7.0, 1.5), (-4.0, -1.5)], 1.5, TEXT_DIM);
    egui::Popup::menu(&resp).show(|ui| {
        for u in g.units() {
            ui.selectable_value(&mut sel, u.label, RichText::new(u.label).font(mono(11.0)));
        }
    });
    prefs.set(g, sel);
}

// Field with reference bodies for a sense of scale (Moon … Sun): a chip sets
// the value to exactly that body's, and the line below says which reference
// the current value is closest to. Used for mass and radius.
pub fn ref_field(
    ui: &mut Ui,
    id_salt: &str,
    label: &str,
    group: UnitGroup,
    refs: &[Unit], // also present in the group's unit list, under the same labels
    value: f64,
    prefs: &mut UnitPrefs,
) -> FieldOut {
    let mut out = FieldOut::default();
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 6.0;
        out = field(ui, id_salt, label, FieldUnit::Group(group), value, None, prefs);

        ui.columns(refs.len(), |cols| {
            for (col, r) in cols.iter_mut().zip(refs) {
                col.spacing_mut().item_spacing.x = 4.0;
                let active = value == r.factor;
                col.spacing_mut().button_padding.x = 2.0;
                let mut b = Button::new(RichText::new(r.label).size(12.0)).stroke(LINE).corner_radius(PILL);
                if active {
                    b = b.fill(ACTION);
                }
                if col.add_sized(vec2(col.available_width(), 26.0), b).clicked() {
                    out.value = Some(r.factor);
                    prefs.set(group, r.label);
                }
            }
        });

        // Closest reference on a log scale, if the value is within 1000× of it.
        let nearest = (value > 0.0)
            .then(|| {
                refs.iter()
                    .map(|r| (r, (value / r.factor).log10().abs()))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .filter(|(_, dist)| *dist < 3.0)
            })
            .flatten();
        if let Some((r, _)) = nearest
            && prefs.label(group) != r.label
        {
            ui.label(tag(&format!("≈ {} × {}", to_precision(value / r.factor, 3), r.label)));
        }
    });
    out
}

// Row of mutually exclusive options; returns the clicked one, if any.
// Expects a right-to-left layout, so the options are added last to first.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, options: &[(T, &str)], current: T) -> Option<T> {
    let mut picked = None;
    Frame::new().fill(SURFACE).stroke(LINE).corner_radius(13).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().button_padding = vec2(10.0, 0.0);
        for (i, &(v, label)) in options.iter().enumerate().rev() {
            // only the outer ends are round
            let left = if i == 0 { 11 } else { 0 };
            let right = if i == options.len() - 1 { 11 } else { 0 };
            let mut b = Button::new(RichText::new(label).size(12.0))
                .corner_radius(CornerRadius { nw: left, sw: left, ne: right, se: right })
                .min_size(vec2(0.0, 22.0));
            if v == current {
                b = b.fill(ACTION);
            }
            if ui.add(b).clicked() {
                picked = Some(v);
            }
            if i > 0 {
                let (line, _) = ui.allocate_exact_size(vec2(LINE.width, 22.0), Sense::hover());
                ui.painter().rect_filled(line, 0, INK);
            }
        }
    });
    picked
}

// Checkbox in the panel style: an outlined square, filled when on.
pub fn check(ui: &mut Ui, value: &mut bool, text: &str) -> Response {
    let mut resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
            let p = ui.painter();
            p.rect(rect, 4, if *value { INK } else { SURFACE }, LINE, StrokeKind::Inside);
            if *value {
                polyline(p, rect.center(), &[(-4.0, 0.0), (-1.0, 3.0), (4.0, -3.0)], 2.0, SURFACE);
            }
            ui.label(RichText::new(text).size(12.0).color(TEXT_DIM));
        })
        .response
        .interact(Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
