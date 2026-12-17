//! Searchable preference sections and a live flip preview.
use crate::state::settings::Section;
use crate::{
    audio::{Audio, TONES},
    state::settings::Settings,
    ui::components::{
        card_panel,
        flip_group::{self, Part},
    },
};
use chrono::{Local, Timelike};
use eframe::egui::{self, Ui};

/// Transient preference editor state.
#[derive(Default)]
pub struct Preferences {
    query: String,
    files: crate::ui::components::transfer::Transfer,
    pending: Option<Section>,
    undo: Option<(Section, Settings, f64)>,
}

fn choices(ui: &mut Ui, title: &str, index: &mut usize, items: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(title);
        ui.spacing_mut().button_padding.x = 9.;
        for (i, name) in items.iter().enumerate() {
            ui.selectable_value(index, i, *name);
        }
    });
}

fn themes(ui: &mut Ui, s: &mut Settings) {
    use crate::theme::{presets, style::rgb};
    ui.horizontal_wrapped(|ui| {
        for (i, name) in presets::NAMES.iter().enumerate() {
            let p = if i == 8 {
                s.theme.custom
            } else {
                presets::preset(i)
            };
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(132., 62.), egui::Sense::click());
            let active = i == s.theme.index;
            let painter = ui.painter();
            let stroke = if active || response.hovered() {
                egui::Stroke::new(2.0_f32, ui.visuals().hyperlink_color)
            } else {
                ui.visuals().widgets.noninteractive.bg_stroke
            };
            painter.rect(
                rect,
                10.,
                rgb(p.background),
                stroke,
                egui::StrokeKind::Inside,
            );
            for (j, c) in [p.card, p.digit, p.accent].into_iter().enumerate() {
                painter.circle_filled(
                    rect.left_top() + egui::vec2(18. + 18. * j as f32, 18.),
                    6.,
                    rgb(c),
                );
            }
            painter.text(
                rect.left_bottom() + egui::vec2(12., -17.),
                egui::Align2::LEFT_CENTER,
                *name,
                egui::FontId::proportional(14.),
                crate::theme::style::ink(rgb(p.background)),
            );
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, active, *name)
            });
            if response.on_hover_text(format!("Use {name}")).clicked() {
                s.theme.index = i;
            }
        }
    });
    if s.theme.index != 8 {
        if ui.button("Customize current palette").clicked() {
            s.theme.custom = s.palette();
            s.theme.index = 8;
        }
    } else {
        let p = &mut s.theme.custom;
        ui.horizontal_wrapped(|ui| {
            for (name, field) in [
                ("Card", &mut p.card),
                ("Digit", &mut p.digit),
                ("Background", &mut p.background),
                ("Accent", &mut p.accent),
                ("Hinge", &mut p.hinge),
            ] {
                let mut color = rgb(*field);
                ui.vertical(|ui| {
                    ui.label(name);
                    if ui
                        .color_edit_button_srgba(&mut color)
                        .on_hover_text(name)
                        .changed()
                    {
                        *field = u32::from_be_bytes([0, color.r(), color.g(), color.b()]);
                    }
                });
            }
        });
        if p.readable() != *p {
            ui.weak("Contrast adjusted for readability. Your chosen colors are retained.");
        }
    }
}
fn appearance(ui: &mut Ui, s: &mut Settings) {
    let a = &mut s.appearance;
    choices(
        ui,
        "Layout",
        &mut a.layout,
        &["Horizontal", "Stacked", "Compact", "Minimal"],
    );
    choices(ui, "Font", &mut a.font, &["Barlow Condensed", "Monospace"]);
    choices(ui, "Flip", &mut a.style, &["Eased", "Linear", "Instant"]);
    ui.add(
        egui::Slider::new(&mut a.speed, 100..=950)
            .suffix(" ms")
            .text("Flip duration"),
    );
    ui.add(egui::Slider::new(&mut a.scale, 0.4..=1.5).text("Card size"));
    ui.add(egui::Slider::new(&mut a.radius, 0.0..=32.).text("Corner radius"));
    ui.add(egui::Slider::new(&mut a.gap, 2.0..=32.).text("Gap"));
    ui.add(egui::Slider::new(&mut a.opacity, 0.3..=1.).text("Window opacity"));
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut a.hinge, "Hinges");
        ui.checkbox(&mut a.shadows, "Shadows");
        ui.checkbox(&mut a.gradient, "Gradient background");
    });
}

fn preview(ui: &mut Ui, s: &Settings, h: f32) {
    let now = Local::now();
    ui.strong("Live preview");
    flip_group::show(
        ui,
        "preview",
        &[
            Part::pair(now.minute() as u64),
            Part::pair(now.second() as u64),
        ],
        s,
        h,
    );
    ui.weak(format!(
        "Digit contrast   {:.1} to 1",
        s.palette().contrast()
    ));
}

impl Preferences {
    /// Draw the editor with a persistent preview on larger windows.
    pub fn show(&mut self, ui: &mut Ui, s: &mut Settings, audio: &mut Audio) {
        if ui.available_width() > 850. {
            egui::SidePanel::right("preview-pane")
                .resizable(false)
                .exact_width(ui.available_width() * 0.34)
                .frame(egui::Frame::new().inner_margin(16))
                .show_inside(ui, |ui| {
                    preview(ui, s, ui.available_height().min(290.));
                });
        } else {
            preview(ui, s, ui.available_height().min(106.));
        }
        ui.horizontal_wrapped(|ui| {
            ui.heading("Settings");
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Search settings")
                    .desired_width(185.),
            );
            if !self.query.is_empty() && ui.button("Clear").clicked() {
                self.query.clear();
            }
        });
        let query = self.query.trim().to_lowercase();
        let found = std::cell::Cell::new(false);
        let matches = |terms: &str| {
            let hit = terms.contains(&query);
            if hit {
                found.set(true);
            }
            hit
        };
        egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
            if matches("appearance layout horizontal stacked compact minimal card size scale corner radius gap hinges shadows font speed duration flip style background gradient solid window opacity"){
                card_panel::show(ui,"Appearance",|ui|appearance(ui,s));
                if ui.small_button("Reset appearance").clicked(){self.pending=Some(Section::Appearance);}
            }
            if matches("theme colors palette preset custom card digit background accent hinge black light midnight blue retro orange solarized neon forest wood"){
                card_panel::show(ui,"Theme",|ui|themes(ui,s));
                if ui.small_button("Reset theme").clicked(){self.pending=Some(Section::Theme);}
            }
            if matches("behavior startup start tab clock time hour 12 24 date format week day sunday monday always on top fullscreen window position size remember auto hide burn in pixel drift reduce motion seconds timezone"){
                card_panel::show(ui,"Behavior",|ui|behavior(ui,s));
                if ui.small_button("Reset behavior").clicked(){self.pending=Some(Section::Behavior);}
            }
            if matches("sound audio flip tick alarm timer test master volume tone desktop notifications"){
                card_panel::show(ui,"Sound",|ui|{
                    let v=&mut s.sound;
                    ui.add(egui::Slider::new(&mut v.volume,0.0..=1.).text("Master volume"));
                    ui.checkbox(&mut v.tick,"Soft click on flip");
                    ui.add_enabled(cfg!(feature="notifications"),egui::Checkbox::new(&mut v.notify,"Desktop notifications"));
                    choices(ui,"New alarms",&mut v.alarm,&TONES);
                    choices(ui,"Timers and study",&mut v.timer,&TONES);
                    ui.horizontal_wrapped(|ui|{
                        for (name,tone) in [("Test alarm",Some(v.alarm)),("Test timer",Some(v.timer)),("Test tick",None)]{
                            if ui.button(name).clicked(){audio.play(tone,v.volume);}
                        }
                    });
                });
                if ui.small_button("Reset sound").clicked(){self.pending=Some(Section::Sound);}
            }
            if matches("data import export settings json backup"){
                card_panel::show(ui,"Data",|ui|self.files.controls(ui,s));
            }
            if matches("reset defaults all global"){
                ui.add_space(12.);
                if ui.button("Reset all settings").clicked(){self.pending=Some(Section::All);}
            }
            if !found.get(){ui.weak("No matching settings. Try a shorter search.");}
        });
    }
}
fn behavior(ui: &mut Ui, s: &mut Settings) {
    use crate::ui::components::tab_bar::Tab;
    let b = &mut s.behavior;
    ui.horizontal_wrapped(|ui| {
        ui.label("Start tab");
        egui::ComboBox::from_id_salt("initial")
            .selected_text(b.start.name())
            .show_ui(ui, |ui| {
                for t in Tab::ALL {
                    ui.selectable_value(&mut b.start, t, t.name());
                }
            });
    });
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut b.h24, "24-hour time");
        ui.checkbox(&mut b.seconds, "Seconds");
        ui.checkbox(&mut b.date, "Date");
        ui.checkbox(&mut b.zone, "Time zone");
    });
    choices(
        ui,
        "Date format",
        &mut b.format,
        &["Long", "Short", "YYYY-MM-DD", "DD/MM/YYYY"],
    );
    ui.horizontal_wrapped(|ui| {
        ui.label("Week begins");
        ui.selectable_value(&mut b.sunday, false, "Monday");
        ui.selectable_value(&mut b.sunday, true, "Sunday");
    });
    for (value, label) in [
        (&mut b.top, "Always on top"),
        (&mut b.fullscreen, "Start fullscreen"),
        (&mut b.remember, "Remember window size and position"),
        (&mut b.hide, "Hide controls when idle in fullscreen"),
        (&mut b.drift, "Prevent burn-in with slow pixel drift"),
        (&mut b.reduced, "Reduce motion"),
    ] {
        ui.checkbox(value, label);
    }
}
impl Preferences {
    /// Block shortcuts while confirming a reset.
    pub fn confirming(&self) -> bool {
        self.pending.is_some() || self.files.confirming()
    }

    /// Handle confirmation and time-limited undo across tab changes.
    pub fn overlays(&mut self, ctx: &egui::Context, s: &mut Settings) {
        let now = ctx.input(|i| i.time);
        if let Some(section) = self.pending {
            let modal=egui::Modal::new(egui::Id::new("reset")).show(ctx,|ui|{
                ui.set_max_width((ctx.screen_rect().width()-64.).min(380.));
                let label=if section==Section::All{"all preferences".to_owned()}else{format!("{section:?}").to_lowercase()};
                ui.heading(format!("Reset {label}?"));
                ui.label("This restores default values. Alarms, countdowns and focus history will be kept.");
                ui.horizontal(|ui|{
                    if ui.button("Cancel").clicked(){self.pending=None;}
                    if crate::ui::components::button::primary(ui,"Reset").clicked(){
                        self.undo=Some((section,s.clone(),now+8.));
                        s.reset(section);
                        self.pending=None;
                    }
                });
            });
            if modal.should_close() {
                self.pending = None;
            }
        }
        if self.pending.is_none() {
            self.files.update(ctx, s);
        }
        if !self.confirming() {
            if let Some((section, backup, until)) = &self.undo {
                if now >= *until {
                    self.undo = None;
                } else if crate::ui::components::toast::show(ctx, "Defaults restored", "Undo") {
                    s.restore(*section, backup);
                    self.undo = None;
                }
            }
        }
    }
}
