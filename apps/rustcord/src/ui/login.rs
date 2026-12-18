//! Native Spacebar Login / Register / Token screen.

use crate::app::RustCord;
use crate::backend::Command;
use eframe::egui::{self, vec2, Align2, CentralPanel, Color32, Frame, Key, Rect, RichText, Sense, Stroke, TextEdit, UiBuilder};

const NOTICE: f32 = 36.0;

impl RustCord {
    pub fn login_ui(&mut self, ctx: &egui::Context) {
        let t = self.theme.clone();
        self.login.webview_rect = None;
        CentralPanel::default().frame(Frame::none().fill(t.bg_tertiary)).show(ctx, |ui| {
            let mut area = ui.max_rect();
            let adding = self.adding_account && self.login.notice.is_none();
            let notice = self.login.notice.clone().or_else(|| adding.then(|| crate::i18n::tr("Log in to add an account").to_string()));
            if let Some(text) = notice {
                let galley = ui.painter().layout(text, crate::style::medium(14.0), Color32::WHITE, (area.width() - 2.0 * NOTICE).max(100.0));
                let bar = Rect::from_min_size(area.min, vec2(area.width(), NOTICE.max(galley.size().y + 18.0)));
                area.min.y = bar.bottom();
                ui.painter().rect_filled(bar, 0.0, if adding { t.accent } else { t.danger });
                let text_rect = Align2::CENTER_CENTER.anchor_size(bar.center(), galley.size());
                ui.painter().galley(text_rect.min, galley, Color32::WHITE);
                let close = Rect::from_center_size(egui::pos2(bar.right() - NOTICE / 2.0, bar.center().y), vec2(24.0, 24.0));
                let b = ui.interact(close, egui::Id::new("login_notice_close"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let c = if b.hovered() { Color32::WHITE } else { crate::style::rgba(255, 255, 255, 200) };
                let (m, h) = (ui.painter().round_pos_to_pixels(close.center()), 4.5);
                ui.painter().line_segment([m + vec2(-h, -h), m + vec2(h, h)], Stroke::new(1.5_f32, c));
                ui.painter().line_segment([m + vec2(-h, h), m + vec2(h, -h)], Stroke::new(1.5_f32, c));
                if b.clicked() {
                    if self.adding_account {
                        self.cancel_add_account();
                    } else {
                        self.login.notice = None;
                    }
                }
            }

            let card_w = (area.width() - 32.0).clamp(280.0, 440.0);
            let card_h: f32 = if self.login.register_mode { 430.0 } else if self.login.token_mode { 300.0 } else { 370.0 };
            let card = Rect::from_center_size(area.center(), vec2(card_w, card_h.min(area.height() - 24.0)));
            ui.painter().rect_filled(card, 8.0, t.bg_primary);
            ui.painter().rect_stroke(card, 8.0, Stroke::new(1.0, t.border_subtle));

            let mut submit = false;
            ui.allocate_new_ui(UiBuilder::new().max_rect(card.shrink(28.0)), |ui| {
                ui.vertical(|ui| {
                    let heading = if self.login.register_mode {
                        "Create an account"
                    } else if self.login.token_mode {
                        "Log in with Token"
                    } else {
                        "Welcome back!"
                    };
                    ui.vertical_centered(|ui| {
                        ui.label(crate::style::bold(heading).size(22.0).color(t.header_primary));
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("Server: {}", discord::http::origin_base())).size(12.5).color(t.text_muted));
                    });
                    ui.add_space(16.0);

                    let field_w = ui.available_width();
                    if self.login.token_mode {
                        ui.label(crate::style::bold("TOKEN").size(11.0).color(t.header_secondary));
                        ui.add_space(4.0);
                        let resp = ui.add_sized(
                            [field_w, 36.0],
                            TextEdit::singleline(&mut self.login.token_input)
                                .password(!self.login.show_password)
                                .text_color(t.text_normal)
                                .margin(vec2(10.0, 8.0)),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            submit = true;
                        }
                    } else {
                        ui.label(crate::style::bold("EMAIL").size(11.0).color(t.header_secondary));
                        ui.add_space(4.0);
                        let r_email = ui.add_sized(
                            [field_w, 36.0],
                            TextEdit::singleline(&mut self.login.email)
                                .text_color(t.text_normal)
                                .margin(vec2(10.0, 8.0)),
                        );
                        if r_email.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            submit = true;
                        }

                        if self.login.register_mode {
                            ui.add_space(10.0);
                            ui.label(crate::style::bold("USERNAME").size(11.0).color(t.header_secondary));
                            ui.add_space(4.0);
                            let r_user = ui.add_sized(
                                [field_w, 36.0],
                                TextEdit::singleline(&mut self.login.username)
                                    .text_color(t.text_normal)
                                    .margin(vec2(10.0, 8.0)),
                            );
                            if r_user.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                submit = true;
                            }
                        }

                        ui.add_space(10.0);
                        ui.label(crate::style::bold("PASSWORD").size(11.0).color(t.header_secondary));
                        ui.add_space(4.0);
                        let r_pw = ui.add_sized(
                            [field_w, 36.0],
                            TextEdit::singleline(&mut self.login.password)
                                .password(!self.login.show_password)
                                .text_color(t.text_normal)
                                .margin(vec2(10.0, 8.0)),
                        );
                        if r_pw.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            submit = true;
                        }
                    }

                    ui.add_space(6.0);
                    ui.checkbox(&mut self.login.show_password, RichText::new("Show password / token").size(12.0).color(t.text_muted));

                    if let Some(err) = &self.login.error {
                        ui.add_space(6.0);
                        ui.label(RichText::new(err).size(12.5).color(t.danger));
                    }

                    ui.add_space(12.0);
                    let btn_label = if self.login.register_mode {
                        "Continue"
                    } else {
                        "Log In"
                    };
                    if super::button::Button::primary(btn_label)
                        .width(field_w)
                        .loading(self.login.busy)
                        .enabled(!self.login.busy)
                        .show(ui, &t)
                        .clicked()
                    {
                        submit = true;
                    }

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        let toggle_text = if self.login.register_mode {
                            "Already have an account?"
                        } else {
                            "Need an account? Register"
                        };
                        if ui.link(RichText::new(toggle_text).size(13.0).color(t.text_link)).clicked() {
                            self.login.register_mode = !self.login.register_mode;
                            self.login.token_mode = false;
                            self.login.error = None;
                        }
                        ui.add_space(10.0);
                        let tok_text = if self.login.token_mode { "Use Email" } else { "Use Token" };
                        if ui.link(RichText::new(tok_text).size(13.0).color(t.text_link)).clicked() {
                            self.login.token_mode = !self.login.token_mode;
                            self.login.register_mode = false;
                            self.login.error = None;
                        }
                    });
                });
            });

            if submit && !self.login.busy {
                if self.login.token_mode {
                    let tok = self.login.token_input.trim().to_owned();
                    if tok.is_empty() {
                        self.login.error = Some("Enter a token.".into());
                    } else {
                        self.login.error = None;
                        self.login_with_token(tok);
                    }
                } else if self.login.register_mode {
                    let email = self.login.email.trim().to_owned();
                    let username = self.login.username.trim().to_owned();
                    let password = self.login.password.clone();
                    if email.is_empty() || username.is_empty() || password.is_empty() {
                        self.login.error = Some("Fill in email, username, and password.".into());
                    } else {
                        self.login.busy = true;
                        self.login.error = None;
                        self.backend.send(Command::SpacebarRegister { email, username, password });
                    }
                } else {
                    let login = self.login.email.trim().to_owned();
                    let password = self.login.password.clone();
                    if login.is_empty() || password.is_empty() {
                        self.login.error = Some("Enter your email and password.".into());
                    } else {
                        self.login.busy = true;
                        self.login.error = None;
                        self.backend.send(Command::SpacebarLogin { login, password });
                    }
                }
            }
        });
    }
}
