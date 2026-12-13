//! Favorite and snippet dialogs and the settings page.

use super::*;
use crate::snippet;

pub(crate) struct SnippetPrompt {
    pub title: String,
    templates: Vec<String>,
    pub fields: Vec<(String, String)>,
    pub focus: usize,
    opening: bool,
}

impl SnippetPrompt {
    pub(crate) fn new(title: &str, templates: Vec<String>, last: &HashMap<String, String>) -> Self {
        let mut defaults = HashMap::new();
        let mut names = Vec::new();
        for template in &templates {
            for var in snippet::vars(template) {
                let default = defaults.entry(var.name.clone()).or_insert_with(|| {
                    names.push(var.name.clone());
                    None
                });
                if default.is_none() {
                    *default = var.default;
                }
            }
        }
        let fields = names
            .into_iter()
            .map(|name| {
                let value = last
                    .get(&name)
                    .cloned()
                    .or_else(|| defaults.remove(&name).flatten())
                    .unwrap_or_default();
                (name, value)
            })
            .collect();
        Self {
            title: title.to_owned(),
            templates,
            fields,
            focus: 0,
            opening: true,
        }
    }

    fn preview(&self, font_id: FontId, color: Color32, accent: Color32) -> egui::text::LayoutJob {
        let values: HashMap<_, _> = self
            .fields
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
            .collect();
        let normal = egui::TextFormat::simple(font_id.clone(), color);
        let unfilled = egui::TextFormat::simple(font_id, accent);
        let mut job = egui::text::LayoutJob::default();
        for (index, template) in self.templates.iter().enumerate() {
            if index > 0 {
                job.append("\n", 0.0, normal.clone());
            }
            let mut end = 0;
            for placeholder in snippet::placeholders(template) {
                job.append(&template[end..placeholder.range.start], 0.0, normal.clone());
                match values
                    .get(placeholder.name)
                    .filter(|value| !value.is_empty())
                {
                    Some(value) => job.append(value, 0.0, normal.clone()),
                    None => job.append(
                        &format!("{{{{{}}}}}", placeholder.name),
                        0.0,
                        unfilled.clone(),
                    ),
                }
                end = placeholder.range.end;
            }
            job.append(&template[end..], 0.0, normal.clone());
        }
        job
    }
}

pub(crate) enum SnippetOutcome {
    Pending,
    Submit(Vec<(String, String)>),
    Cancel,
}

/// Draw each frame while active. Discard the prompt after Submit or Cancel.
pub(crate) fn snippet_prompt(
    ctx: &egui::Context,
    p: &mut SnippetPrompt,
    action: &str,
) -> SnippetOutcome {
    let colors = palette(ctx);
    let opening = std::mem::take(&mut p.opening);
    let (cancel_key, submit_key, backward, forward) = ctx.input_mut(|input| {
        if opening {
            // Space and unmodified wheel digits also emit text when activating an item.
            input.events.retain(|event| {
                !matches!(
                    event,
                    egui::Event::Text(_) | egui::Event::Paste(_) | egui::Event::Ime(_)
                )
            });
        }
        let cancel = input.consume_key(Modifiers::NONE, Key::Escape);
        let submit = input.consume_key(Modifiers::NONE, Key::Enter);
        let backward = input.count_and_consume_key(Modifiers::SHIFT, Key::Tab);
        let forward = input.count_and_consume_key(Modifiers::NONE, Key::Tab);
        (cancel, submit, backward, forward)
    });

    let tabbing = forward + backward > 0;
    let count = p.fields.len();
    if count > 0 {
        p.focus = (p.focus.min(count - 1) + forward % count + count - backward % count) % count;
    }
    if tabbing {
        // egui processes Tab for focus traversal before the key can be consumed.
        // Clear its starting focus and apply our wrapped field index after layout.
        ctx.memory_mut(|memory| {
            if let Some(id) = memory.focused() {
                memory.surrender_focus(id);
            }
        });
    }

    let mut cancel = cancel_key;
    // The Enter that opens the prompt may still be present in its first frame.
    let mut submit = submit_key && !opening;
    egui::Modal::new(Id::new("snippet_prompt"))
        .frame(Frame::window(&ctx.style()))
        .show(ctx, |ui| {
            let width = (ctx.screen_rect().width() - 32.0).clamp(0.0, 340.0);
            ui.set_width(width);
            let title = if p.title.trim().is_empty() {
                "Fill snippet"
            } else {
                &p.title
            };
            ui.heading(title);
            ui.add_space(6.0);
            let focus_field = ScrollArea::vertical()
                .id_salt("snippet_fields")
                .max_height(210.0)
                .show(ui, |ui| {
                    ui.visuals_mut().selection.stroke = Stroke::new(1.5_f32, colors.accent);
                    let mut focus_field = None;
                    for (index, (name, value)) in p.fields.iter_mut().enumerate() {
                        let label =
                            ui.label(RichText::new(name.as_str()).size(12.0).color(colors.dim));
                        let id = Id::new(("snippet_field", index));
                        if opening && !tabbing && index == p.focus {
                            ui.memory_mut(|memory| memory.request_focus(id));
                        }
                        let field = ui
                            .add(
                                TextEdit::singleline(value)
                                    .id(id)
                                    .font(egui::TextStyle::Monospace)
                                    .background_color(colors.hover)
                                    .desired_width(f32::INFINITY),
                            )
                            .labelled_by(label.id);
                        if (opening || tabbing) && index == p.focus {
                            field.scroll_to_me(None);
                            focus_field = Some(field);
                        } else if !tabbing && field.has_focus() {
                            p.focus = index;
                        }
                        ui.add_space(6.0);
                    }
                    focus_field
                })
                .inner;

            ui.label(RichText::new("Preview").size(12.0).color(colors.dim));
            ScrollArea::vertical()
                .id_salt("snippet_preview")
                .max_height(110.0)
                .show(ui, |ui| {
                    let font = egui::TextStyle::Monospace.resolve(ui.style());
                    let preview = p.preview(font, ui.visuals().text_color(), colors.accent);
                    ui.add(egui::Label::new(preview).wrap());
                });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                submit |= accent_button(ui, action).clicked();
                cancel |= ui.button("Cancel").clicked();
            });
            ui.label(
                RichText::new(format!("Tab next · Enter {action} · Esc cancel"))
                    .size(11.0)
                    .color(colors.dim),
            );

            if let Some(field) = focus_field
                && !field.has_focus()
            {
                field.request_focus();
            }
        });

    if cancel {
        SnippetOutcome::Cancel
    } else if submit {
        SnippetOutcome::Submit(p.fields.clone())
    } else {
        SnippetOutcome::Pending
    }
}

impl App {
    pub(super) fn editor_window(&mut self, ctx: &egui::Context) {
        let colors = palette(ctx);
        let Some(ed) = self.editor.as_mut() else {
            return;
        };
        let mut save = false;
        let mut cancel = false;
        let groups: Vec<(u64, String)> = self
            .store
            .groups
            .iter()
            .map(|g| (g.id, self.store.group_path(g.id)))
            .collect();
        let title = if ed.id.is_some() {
            "Edit favorite"
        } else {
            "Add favorite"
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_size([340.0, 0.0])
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Title (shown on the wheel)")
                        .size(12.0)
                        .color(colors.dim),
                );
                ui.add(
                    TextEdit::singleline(&mut ed.title)
                        .desired_width(f32::INFINITY)
                        .hint_text("E.g. email signature"),
                );
                ui.add_space(6.0);
                ui.label(RichText::new("Group").size(12.0).color(colors.dim));
                let current = groups
                    .iter()
                    .find(|(id, _)| *id == ed.group)
                    .map(|(_, n)| n.clone())
                    .unwrap_or_default();
                egui::ComboBox::from_id_salt("fav_group")
                    .selected_text(current)
                    .width(320.0)
                    .show_ui(ui, |ui| {
                        for (id, name) in &groups {
                            ui.selectable_value(&mut ed.group, *id, name);
                        }
                    });
                ui.add_space(6.0);
                match &ed.content {
                    Content::Text { .. } => {
                        ui.label(RichText::new("Content").size(12.0).color(colors.dim));
                        ui.add(
                            TextEdit::multiline(&mut ed.text)
                                .desired_rows(5)
                                .desired_width(f32::INFINITY),
                        );
                    }
                    Content::Image { w, h, .. } => {
                        ui.label(
                            RichText::new(format!("Content: image {w}×{h}")).color(colors.dim),
                        );
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if accent_button(ui, "Save").clicked() {
                        save = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel = true;
                    }
                });
            });
        if cancel {
            self.editor = None;
        }
        if !save {
            return;
        }
        let Some(ed) = self.editor.take() else { return };
        let content = match ed.content {
            Content::Text { .. } => Content::Text {
                text: ed.text.clone(),
            },
            other => other,
        };
        if let Content::Text { text } = &content
            && text.is_empty()
        {
            return;
        }
        let title = if ed.title.trim().is_empty() {
            content.preview(28)
        } else {
            ed.title.trim().to_string()
        };
        self.last_group = Some(ed.group);
        match ed.id {
            Some(id) => {
                if let Some(f) = self.store.favorites.iter_mut().find(|f| f.id == id) {
                    f.title = title;
                    f.content = content;
                    f.group = ed.group;
                }
            }
            None => {
                let id = self.store.new_id();
                self.store.favorites.push(Favorite {
                    id,
                    group: ed.group,
                    title,
                    content,
                    lower: String::new(),
                    ..Default::default()
                });
            }
        }
        self.store.reindex();
        self.dirty = true;
    }

    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        ui.painter()
            .rect_filled(ui.max_rect(), CornerRadius::ZERO, colors.bg);
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = 28.0;
        ui.spacing_mut().scroll.foreground_color = true;
        // Selectable labels would take the drag that moves the window.
        ui.style_mut().interaction.selectable_labels = false;
        ui.style_mut()
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.0));
        ui.visuals_mut().override_text_color = Some(colors.text);
        let widgets = &mut ui.visuals_mut().widgets;
        for visuals in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            visuals.fg_stroke.color = colors.dim;
            visuals.bg_fill = colors.hover;
            visuals.weak_bg_fill = colors.hover;
            visuals.corner_radius = CornerRadius::same(7);
            visuals.expansion = 0.0;
        }
        widgets.inactive.bg_stroke = Stroke::NONE;
        widgets.hovered.bg_stroke = Stroke::new(1.0_f32, colors.dim);
        widgets.active.bg_stroke = Stroke::new(1.0_f32, colors.accent);
        widgets.open.bg_stroke = Stroke::new(1.0_f32, colors.line);

        ScrollArea::vertical()
            .auto_shrink([false, false])
            // A drag on the page moves the window; the wheel and the scroll bar still scroll.
            .drag_to_scroll(false)
            .show(ui, |ui| {
                let width = (ui.available_width() - 40.0).clamp(0.0, 560.0);
                let mut bounds = ui.available_rect_before_wrap();
                bounds.set_width(width);
                let offset = (ui.available_width() - width) / 2.0;
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(bounds.translate(vec2(offset, 0.0))),
                    |ui| {
                        ui.set_width(width);
                        self.settings_sections(ui);
                        ui.add_space(20.0);
                    },
                );
            });
    }

    fn settings_sections(&mut self, ui: &mut Ui) {
        let colors = palette(ui.ctx());
        settings_card(ui, "General", |ui| {
            settings_row(ui, "Theme", None, |ui| {
                let current = self.shot_theme.unwrap_or(self.store.settings.theme);
                egui::ComboBox::from_id_salt("theme")
                    .selected_text(current.label())
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for theme in Theme::ALL {
                            if ui
                                .selectable_label(current == theme, theme.label())
                                .clicked()
                            {
                                self.dirty |= self.store.settings.theme != theme;
                                self.store.settings.theme = theme;
                                ui.ctx().request_repaint();
                            }
                        }
                    });
            });
            if settings_switch(
                ui,
                "Start at login",
                Some("Runs hidden in the menu bar or system tray"),
                &mut self.store.settings.launch_at_login,
            ) {
                self.dirty = true;
                self.apply_launch_at_login();
            }
        });
        if let Some(err) = &self.login_error {
            settings_note(ui, format!("⚠ {err}"), colors.error);
        }

        settings_card(ui, "History", |ui| {
            settings_row(ui, "Items to keep", None, |ui| {
                let s = &mut self.store.settings;
                let spacing = ui.spacing_mut();
                spacing.slider_width = 106.0;
                spacing.interact_size = vec2(52.0, 22.0);
                let width = spacing.slider_width + spacing.item_spacing.x + spacing.interact_size.x;
                if ui
                    .allocate_ui_with_layout(
                        vec2(width, 22.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                egui::Slider::new(
                                    &mut s.history_limit,
                                    store::HISTORY_MIN..=store::HISTORY_MAX,
                                )
                                .logarithmic(true)
                                .step_by(50.0)
                                .trailing_fill(true),
                            )
                        },
                    )
                    .inner
                    .changed()
                {
                    self.dirty = true;
                }
            });
            if self.shot.is_none() && self.store.history.len() > self.store.settings.history_limit {
                self.store.trim();
            }
            let s = &mut self.store.settings;
            if settings_switch(
                ui,
                "Skip sensitive copies",
                Some("Passwords, temporary copies and automatically generated copies"),
                &mut s.skip_concealed,
            ) {
                self.skip_concealed
                    .store(s.skip_concealed, Ordering::Relaxed);
                self.dirty = true;
            }
            settings_row(ui, "When copying the same item again", None, |_| {});
            let before = s.duplicates;
            for (label, choice) in [
                (
                    "Skip if it matches the latest item",
                    store::Duplicates::NotWhenOnTop,
                ),
                ("Skip if it’s already in history", store::Duplicates::Never),
                ("Always add a new item", store::Duplicates::Allow),
            ] {
                settings_row_with_label(ui, label, None, Sense::CLICK, |ui, clicked| {
                    settings_radio(ui, &mut s.duplicates, choice, label, clicked);
                });
            }
            if s.duplicates != before {
                self.dirty = true;
            }
            self.dirty |= settings_switch(
                ui,
                "Move pasted items to the top",
                None,
                &mut s.move_used_to_top,
            );
        });

        settings_card(ui, "Shortcuts", |ui| {
            let s = &self.store.settings;
            let mut rec = None;
            for (label, shortcut, target) in [
                (
                    "Show or hide the panel",
                    s.hotkey_panel.as_str(),
                    RecTarget::Panel,
                ),
                (
                    "Open favorites wheel",
                    s.hotkey_wheel.as_str(),
                    RecTarget::Wheel,
                ),
                (
                    "Open favorites list",
                    s.hotkey_favorites.as_str(),
                    RecTarget::Favorites,
                ),
            ] {
                if settings_row(ui, label, None, |ui| {
                    settings_hotkey(ui, shortcut, self.recording == Some(target))
                }) {
                    rec = Some(target);
                }
            }
            if let Some(target) = rec {
                self.start_recording(target);
            }
        });
        settings_note(
            ui,
            format!(
                "Click Change, then press the new shortcut (e.g. {}). To set a group shortcut, click its ✏ button in Favorites.",
                store::default_hotkey_panel()
            ),
            colors.dim,
        );
        if self.hotkey_errors.is_empty() && self.hotkeys.mgr.is_some() {
            settings_note(ui, "✔ Shortcuts are active", colors.success);
        }
        for e in &self.hotkey_errors {
            settings_note(ui, format!("⚠ {e}"), colors.error);
        }

        settings_card(ui, "Pasting", |ui| {
            let s = &mut self.store.settings;
            self.dirty |= settings_switch(
                ui,
                "Auto-paste",
                Some("Paste into the active app after choosing an item"),
                &mut s.auto_paste,
            );
            self.dirty |=
                settings_switch(ui, "Hide when clicking outside", None, &mut s.hide_on_blur);
            #[cfg(target_os = "macos")]
            {
                let ok = platform::accessibility_ok();
                let (text, color) = if ok {
                    ("✔ Accessibility permission granted", colors.success)
                } else {
                    (
                        "⚠ Auto-paste needs Accessibility permission",
                        colors.warning,
                    )
                };
                settings_row(
                    ui,
                    RichText::new(text).size(11.5).color(color),
                    None,
                    |ui| {
                        if !ok && ui.button("Grant access…").clicked() {
                            platform::open_accessibility_settings();
                        }
                    },
                );
            }
        });

        settings_card(ui, "Data", |ui| {
            if settings_row(ui, "Export settings", None, |ui| {
                ui.button("Export…").clicked()
            }) && self.shot.is_none()
            {
                let path = rfd::FileDialog::new()
                    .set_title(format!("Export {} settings", crate::DISPLAY_NAME))
                    .add_filter("JSON", &["json"])
                    .set_file_name("copywheel-settings.json")
                    .save_file();
                self.was_focused = false;
                ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
                if let Some(path) = path {
                    self.backup_note = Some(match self.store.export_config(&path) {
                        Ok(()) => {
                            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                            (true, format!("Exported {name}"))
                        }
                        Err(e) => (false, e),
                    });
                }
            }
            if settings_row(ui, "Import settings", None, |ui| {
                ui.button("Import…").clicked()
            }) && self.shot.is_none()
            {
                let path = rfd::FileDialog::new()
                    .set_title(format!("Import {} settings", crate::DISPLAY_NAME))
                    .add_filter("JSON", &["json"])
                    .pick_file();
                self.was_focused = false;
                ui.ctx().send_viewport_cmd(ViewportCommand::Focus);
                if let Some(path) = path {
                    match self.store.import_config(&path) {
                        Ok(res) => {
                            self.skip_concealed
                                .store(self.store.settings.skip_concealed, Ordering::Relaxed);
                            self.reapply_hotkeys();
                            self.apply_launch_at_login();
                            self.store.save();
                            self.dirty = false;
                            self.backup_note = Some((
                                true,
                                format!(
                                    "Imported {} groups and {} favorites.",
                                    res.groups_added, res.favorites_added
                                ),
                            ));
                        }
                        Err(e) => {
                            self.backup_note = Some((false, e));
                        }
                    }
                }
            }

            let dir = store::data_dir();
            let path = dir.display().to_string();
            if settings_row(ui, "Data folder", Some(&path), |ui| {
                ui.button("Open folder").clicked()
            }) && self.shot.is_none()
                && store::create_private_dir(&dir).is_ok()
            {
                platform::open_folder(&dir);
            }
            let label = if self.confirm_clear {
                "Click again to confirm"
            } else {
                "Clear history"
            };
            if settings_row(ui, "Clear history", Some("Favorites are kept."), |ui| {
                ui.button(RichText::new(label).color(colors.danger))
                    .clicked()
            }) && self.shot.is_none()
            {
                if self.confirm_clear {
                    self.store.clear_history();
                    self.dirty = true;
                }
                self.confirm_clear = !self.confirm_clear;
            }
        });
        let device = if cfg!(target_os = "macos") {
            "this Mac"
        } else {
            "this PC"
        };
        settings_note(
            ui,
            format!(
                "Exports contain favorites in plain text. Clipboard history stays on {device}."
            ),
            colors.warning,
        );
        if let Some((ok, note)) = &self.backup_note {
            settings_note(ui, note, if *ok { colors.success } else { colors.error });
        }
    }
}

fn settings_card(ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
    let colors = palette(ui.ctx());
    ui.add_space(18.0);
    ui.label(RichText::new(title).font(bold(13.0)).color(colors.text));
    ui.add_space(6.0);
    Frame::NONE
        .fill(colors.bg2)
        .stroke(Stroke::new(1.0_f32, colors.line))
        .corner_radius(CornerRadius::same(10))
        .show(ui, rows);
}

fn settings_row<R>(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    help: Option<&str>,
    control: impl FnOnce(&mut Ui) -> R,
) -> R {
    settings_row_with_label(ui, label, help, Sense::hover(), |ui, _| control(ui))
}

fn settings_row_with_label<R>(
    ui: &mut Ui,
    label: impl Into<egui::WidgetText>,
    help: Option<&str>,
    label_sense: Sense,
    control: impl FnOnce(&mut Ui, bool) -> R,
) -> R {
    let colors = palette(ui.ctx());
    if ui.cursor().top() > ui.max_rect().top() {
        let (_, line) = ui.allocate_space(vec2(ui.available_width(), 1.0));
        ui.painter().hline(
            line.left() + 13.0..=line.right(),
            line.center().y,
            Stroke::new(1.0_f32, colors.line),
        );
    }
    Frame::NONE
        .inner_margin(Margin::symmetric(13, 6))
        .show(ui, |ui| {
            let width = ui.available_width() * 0.63;
            let label = label.into().into_galley(
                ui,
                Some(egui::TextWrapMode::Wrap),
                width,
                egui::TextStyle::Body,
            );
            let help = help.map(|text| {
                egui::WidgetText::from(RichText::new(text).size(11.5).color(colors.dim))
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Wrap),
                        width,
                        egui::TextStyle::Body,
                    )
            });
            let mut text_size = label.size();
            if let Some(help) = &help {
                text_size.x = text_size.x.max(help.size().x);
                text_size.y += 2.0 + help.size().y;
            }
            let height = text_size.y.max(28.0);
            let label_clicked = std::cell::Cell::new(false);
            egui::containers::Sides::new()
                .height(height)
                .show(
                    ui,
                    |ui| {
                        let clicked = ui
                            .allocate_ui_with_layout(
                                text_size,
                                Layout::top_down(Align::Min),
                                |ui| {
                                    let label = ui.add(egui::Label::new(label).sense(label_sense));
                                    if let Some(help) = help {
                                        ui.add_space(2.0);
                                        ui.label(help);
                                    }
                                    label.clicked()
                                },
                            )
                            .inner;
                        label_clicked.set(clicked);
                    },
                    |ui| {
                        ui.set_min_height(height);
                        control(ui, label_clicked.get())
                    },
                )
                .1
        })
        .inner
}

fn settings_switch(ui: &mut Ui, label: &str, help: Option<&str>, value: &mut bool) -> bool {
    settings_row_with_label(ui, label, help, Sense::CLICK, |ui, label_clicked| {
        if label_clicked {
            *value = !*value;
        }
        let mut response = toggle_switch(ui, value);
        if label_clicked {
            response.mark_changed();
            response.request_focus();
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, label)
        });
        response.changed()
    })
}

fn settings_note(ui: &mut Ui, message: impl Into<String>, color: Color32) {
    ui.add_space(6.0);
    ui.label(RichText::new(message).size(11.5).color(color));
}

fn settings_hotkey(ui: &mut Ui, shortcut: &str, recording: bool) -> bool {
    let colors = palette(ui.ctx());
    if recording {
        Frame::NONE
            .fill(colors.accent)
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Press keys… (Esc cancels)")
                        .size(12.5)
                        .color(colors.on_accent),
                );
            });
        return false;
    }

    let clicked = ui.button("Change").clicked();
    if shortcut.is_empty() {
        ui.label(RichText::new("None").size(12.5).color(colors.dim));
    } else {
        let label = shortcut.trim().parse::<HotKey>().map_or_else(
            |_| shortcut.to_owned(),
            |hotkey| {
                use global_hotkey::hotkey::Modifiers as HotkeyModifiers;
                let mods = Modifiers {
                    mac_cmd: hotkey.mods.contains(HotkeyModifiers::META),
                    ctrl: hotkey.mods.contains(HotkeyModifiers::CONTROL),
                    alt: hotkey.mods.contains(HotkeyModifiers::ALT),
                    shift: hotkey.mods.contains(HotkeyModifiers::SHIFT),
                    ..Modifiers::NONE
                };
                key_label(mods, shortcut.rsplit('+').next().unwrap_or(shortcut).trim())
            },
        );
        let label_width = ui.fonts(|fonts| {
            fonts
                .layout_no_wrap(label.clone(), FontId::proportional(10.5), colors.text)
                .size()
                .x
        });
        let (_, rect) =
            ui.allocate_space(vec2((label_width + 20.0).min(ui.available_width()), 17.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            ui.shrink_clip_rect(rect);
            paint_keycap(ui, rect.right(), rect.center().y, &label);
        });
    }
    clicked
}

#[cfg(test)]
mod snippet_prompt_tests {
    use super::*;

    #[test]
    fn batch_prefills_shared_fields_in_first_use_order() {
        let prompt = SnippetPrompt::new(
            "Favorites",
            vec![
                "{{host}} {{port:53}}".into(),
                "{{host:local}} {{port:54}}".into(),
            ],
            &HashMap::from([("port".into(), "853".into())]),
        );
        assert_eq!(
            prompt.fields,
            [
                ("host".into(), "local".into()),
                ("port".into(), "853".into())
            ]
        );
    }

    #[test]
    fn opening_shortcut_text_does_not_edit_a_reopened_prompt() {
        let ctx = egui::Context::default();
        let mut prompt =
            SnippetPrompt::new("Connect", vec!["{{host:local}}".into()], &HashMap::new());
        let render = |prompt: &mut SnippetPrompt, events| {
            let mut outcome = SnippetOutcome::Pending;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    outcome = snippet_prompt(ctx, prompt, "Copy");
                },
            );
            outcome
        };
        render(&mut prompt, vec![]);
        render(&mut prompt, vec![]);
        let escape = egui::Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert!(matches!(
            render(&mut prompt, vec![escape]),
            SnippetOutcome::Cancel
        ));

        let mut next =
            SnippetPrompt::new("Connect", vec!["{{host:local}}".into()], &HashMap::new());
        render(&mut next, vec![egui::Event::Text("2".into())]);
        assert_eq!(next.fields[0].1, "local");
    }

    #[test]
    fn snippet_renders_unfilled_variables_and_focus_in_accent() {
        let ctx = egui::Context::default();
        ctx.style_mut(|style| style.animation_time = 0.0);
        let mut prompt = SnippetPrompt::new(
            "Connect",
            vec![
                "λ {{host}} {{port:53}} {{host:}}".into(),
                "{{literal}}".into(),
            ],
            &HashMap::from([("literal".into(), "{{host}}".into())]),
        );
        let render = |prompt: &mut SnippetPrompt| {
            ctx.run(egui::RawInput::default(), |ctx| {
                snippet_prompt(ctx, prompt, "Paste");
            })
        };
        render(&mut prompt);
        let output = render(&mut prompt);
        let colors = palette(&ctx);
        let preview = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.job.text.starts_with("λ ") => {
                    Some(&text.galley.job)
                }
                _ => None,
            })
            .expect("preview text");
        assert_eq!(preview.text, "λ {{host}} 53 {{host}}\n{{host}}");
        let highlighted: Vec<_> = preview
            .sections
            .iter()
            .filter(|section| section.format.color == colors.accent)
            .map(|section| &preview.text[section.byte_range.clone()])
            .collect();
        assert_eq!(highlighted, ["{{host}}", "{{host}}"]);
        assert_eq!(output.shapes.iter().filter(|shape| {
            matches!(&shape.shape, egui::Shape::Rect(rect) if rect.stroke == Stroke::new(1.5_f32, colors.accent))
        }).count(), 1);
    }

    #[test]
    fn snippet_keyboard_cycles_fields_and_submits_the_edited_values() {
        let ctx = egui::Context::default();
        let mut prompt = SnippetPrompt::new(
            "Connect",
            vec!["{{host:local}}:{{port:53}}".into()],
            &HashMap::from([("host".into(), "remote".into())]),
        );
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut frame = |events: Vec<egui::Event>| {
            let mut outcome = SnippetOutcome::Pending;
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ctx| {
                    outcome = snippet_prompt(ctx, &mut prompt, "Paste");
                },
            );
            outcome
        };
        let focused = || ctx.memory(|memory| memory.focused());

        let enter = key(Key::Enter, Modifiers::NONE);
        assert!(matches!(
            frame(vec![enter.clone()]),
            SnippetOutcome::Pending
        ));
        assert_eq!(focused(), Some(Id::new(("snippet_field", 0usize))));

        frame(vec![key(Key::Tab, Modifiers::SHIFT)]);
        assert_eq!(focused(), Some(Id::new(("snippet_field", 1usize))));
        frame(vec![key(Key::Tab, Modifiers::NONE)]);
        assert_eq!(focused(), Some(Id::new(("snippet_field", 0usize))));
        frame(vec![key(Key::Tab, Modifiers::NONE)]);
        assert_eq!(focused(), Some(Id::new(("snippet_field", 1usize))));

        let outcome = frame(vec![egui::Event::Text("0".into()), enter]);
        let SnippetOutcome::Submit(values) = outcome else {
            panic!("Enter should submit the snippet");
        };
        let colors = palette(&ctx);
        assert_eq!(
            prompt
                .preview(FontId::monospace(12.0), colors.text, colors.accent)
                .text,
            "remote:530"
        );
        assert_eq!(
            values,
            [
                ("host".into(), "remote".into()),
                ("port".into(), "530".into())
            ]
        );
    }
}
