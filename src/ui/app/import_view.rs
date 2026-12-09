use super::*;

pub(super) fn display_path(path: &str) -> std::borrow::Cow<'_, str> {
    if let Some(network) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{network}").into()
    } else {
        path.strip_prefix(r"\\?\").unwrap_or(path).into()
    }
}

pub(super) fn import_collection_hint(destination: &Path, collection: &str) -> &'static str {
    if collection.is_empty() {
        "Import direkt in den Zielordner möglich"
    } else if crate::core::collection::folder_is_within(destination, Path::new(collection)) {
        "Ziel liegt in der aktiven Sammlung"
    } else {
        "Ziel liegt außerhalb der aktiven Sammlung"
    }
}

/// Beschriftung der Tagesvorschau mit dem Stand eines früheren Imports.
pub(super) fn day_label(day: &str, count: usize, mark: Option<import_queue::DayMark>) -> String {
    let files = plural(count, "Datei", "Dateien");
    match mark {
        Some(mark) => format!("{day}\n{files} · {}", mark.text()),
        None => format!("{day}\n{files}"),
    }
}

impl PhotoApp {
    pub(super) fn preview_import_day(&mut self, day: &str) {
        self.focused = day.to_owned();
    }

    pub(super) fn set_import_day_selected(&mut self, day: &str, selected: bool) {
        if selected && !self.day_locked(day) {
            self.selected.insert(day.to_owned());
        } else {
            self.selected.remove(day);
        }
    }
}

/// Breite der rechten Planspalte im Import einschließlich Kartenrand.
const PLAN_WIDTH: f32 = 300.0;

impl PhotoApp {
    pub(super) fn refresh_import_cache(&mut self) {
        let cache = &mut self.import_cache;
        if cache.revision != self.scan_revision
            || cache.days.is_empty() && !self.scan.files.is_empty()
        {
            *cache = ImportCache {
                revision: self.scan_revision,
                ..Default::default()
            };
            for file in &self.scan.files {
                *cache.days.entry(file.day.clone()).or_default() += 1;
            }
        }
        if cache.selected != self.selected {
            cache.selected = self.selected.clone();
            let files = self
                .scan
                .files
                .iter()
                .filter(|f| self.selected.contains(&f.day))
                .cloned()
                .collect::<Vec<_>>();
            cache.counts = files::counts(&files);
            cache.bytes = files.iter().map(|f| f.size).sum();
            cache.selection = std::sync::Arc::new(files);
        }
        if cache.focused != self.focused {
            cache.focused = self.focused.clone();
            cache.focus_files = std::sync::Arc::new(
                self.scan
                    .files
                    .iter()
                    .filter(|f| f.day == self.focused)
                    .cloned()
                    .collect(),
            );
        }
    }
    pub(super) fn import_view(&mut self, ui: &mut egui::Ui) {
        self.refresh_import_cache();
        Self::header(ui, "Importieren");
        theme::card(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("01  QUELLE").color(theme::ACCENT).strong());
                if ui.button("Importquelle wählen …").clicked() {
                    self.pick(Pick::Source);
                }
                if ui
                    .add_enabled(
                        !self.settings.source.is_empty(),
                        egui::Button::new("Neu einlesen"),
                    )
                    .clicked()
                {
                    self.begin_scan();
                }
                ui.add(
                    egui::Label::new(if self.settings.source.is_empty() {
                        "Speicherkarte oder Fotoordner".into()
                    } else {
                        display_path(&self.settings.source)
                    })
                    .truncate(),
                )
                .on_hover_text(display_path(&self.settings.source));
            });
            let changed = ui
                .checkbox(
                    &mut self.settings.metadata_date,
                    "Nach Aufnahmedatum gruppieren · ohne Metadaten gilt das Dateisystemdatum",
                )
                .changed();
            if changed {
                self.save();
                if !self.settings.source.is_empty() {
                    self.begin_scan();
                }
            }
        });
        ui.add_space(12.0);
        if self.scan.files.is_empty()
            && let Some(offline) = self
                .source_offline
                .clone()
                .filter(|path| *path == self.settings.source)
        {
            self.empty(
                ui,
                &format!("Quelle nicht verbunden: {}", display_path(&offline)),
                "Karte oder Laufwerk einstecken und „Neu einlesen“ wählen, oder einen anderen Ordner wählen.",
            );
            return;
        }
        if self.scan.files.is_empty() {
            let (title, hint) = if self.settings.source.is_empty() {
                (
                    "Keine Importquelle gewählt",
                    "Wähle oben den Ordner mit den Fotos auf deiner Speicherkarte oder Festplatte.",
                )
            } else if self.tasks.iter().any(|task| task.kind == JobKind::Scan) {
                (
                    "Importquelle wird eingelesen …",
                    "Die Aufnahmetage erscheinen hier, sobald die Fotos gefunden sind.",
                )
            } else {
                (
                    "Keine Fotos in der Importquelle gefunden",
                    "Wähle einen anderen Ordner oder lies diese Quelle erneut ein.",
                )
            };
            self.empty(ui, title, hint);
            return;
        }
        let right_width = PLAN_WIDTH;
        let width = (ui.available_width() - right_width - ui.spacing().item_spacing.x).max(300.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(width, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    self.import_days(ui);
                    ui.separator();
                    self.refresh_import_cache();
                    let focused_files = std::sync::Arc::clone(&self.import_cache.focus_files);
                    ui.horizontal_wrapped(|ui| {
                        if self.focused.is_empty() {
                            ui.label(
                                RichText::new("Nächsten Tag oben anklicken, um ihn anzusehen")
                                    .weak(),
                            );
                        } else {
                            ui.label(
                                RichText::new(format!("{} · Vorschau", self.focused)).strong(),
                            );
                        }
                        ui.add(
                            egui::Slider::new(&mut self.zoom, 120.0..=240.0)
                                .show_value(false)
                                .text("Bildgröße"),
                        );
                    });
                    self.source_gallery(ui, &focused_files);
                },
            );
            let plan = ui.allocate_ui_with_layout(
                egui::vec2(right_width, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let selected_files = std::sync::Arc::clone(&self.import_cache.selection);
                    self.import_plan(ui, &selected_files);
                },
            );
            #[cfg(test)]
            {
                self.plan_bounds = Some(plan.response.rect);
            }
            #[cfg(not(test))]
            {
                let _ = plan;
            }
        });
    }
    fn import_days(&mut self, ui: &mut egui::Ui) {
        let days = self.import_cache.days.clone();
        let marks = self.day_marks();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("02  AUFNAHMETAGE").strong());
            if ui
                .small_button("Alle auswählen")
                .on_hover_text("Eingeplante und schon importierte Tage bleiben abgewählt.")
                .clicked()
            {
                self.selected = days
                    .keys()
                    .filter(|day| !marks.get(*day).is_some_and(|m| m.greyed()))
                    .cloned()
                    .collect();
            }
            if ui.small_button("Auswahl leeren").clicked() {
                self.selected.clear();
            }
        });
        egui::ScrollArea::horizontal()
            .id_salt("days")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (day, count) in days.iter().rev() {
                        let mut selected = self.selected.contains(day);
                        let mark = marks.get(day).copied();
                        let text = RichText::new(day_label(day, *count, mark));
                        let text = match mark {
                            // Festgelegte Tage treten zurück, damit die offenen auffallen.
                            Some(m) if m.greyed() && !selected => text.weak(),
                            Some(import_queue::DayMark::Failed) if !selected => {
                                text.strong().color(theme::WARM)
                            }
                            _ => text.strong(),
                        };
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 5.0;
                            if ui.selectable_label(self.focused == *day, text).clicked() {
                                self.preview_import_day(day);
                            }
                            let label = if mark == Some(import_queue::DayMark::Done) {
                                "Erneut importieren"
                            } else {
                                "Importieren"
                            };
                            if ui
                                .add_enabled(
                                    !mark.is_some_and(|mark| mark.locked()),
                                    egui::Checkbox::new(&mut selected, label),
                                )
                                .changed()
                            {
                                self.set_import_day_selected(day, selected);
                            }
                        });
                        ui.add_space(8.0);
                    }
                });
            });
    }
    fn import_plan(&mut self, ui: &mut egui::Ui, selected_files: &[SourceFile]) {
        theme::card(ui).show(ui, |ui| {
            ui.set_width(PLAN_WIDTH - 32.0);
            ui.spacing_mut().item_spacing.y = 6.0;
            egui::ScrollArea::vertical()
                .id_salt("import-plan")
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    self.import_destination(ui);
                    ui.separator();
                    self.import_action(ui, selected_files);
                    egui::CollapsingHeader::new("Dateitypen und Importoptionen")
                        .show(ui, |ui| self.import_options(ui));
                });
        });
    }

    fn import_destination(&mut self, ui: &mut egui::Ui) {
        theme::eyebrow(ui, "03  ZIEL & IMPORT");
        if ui.button("Zielordner wählen …").clicked() {
            self.pick(Pick::Target);
        }
        ui.add(
            egui::Label::new(if self.settings.target.is_empty() {
                "Noch kein Ziel gewählt".into()
            } else {
                display_path(&self.settings.target)
            })
            .wrap(),
        );
        ui.label("Name des neuen Unterordners");
        ui.add(
            egui::TextEdit::singleline(&mut self.folder_name)
                .hint_text("z. B. 2026-11 Herbsturlaub")
                .desired_width(f32::INFINITY),
        );
        let validation = files::validate_folder(&self.folder_name);
        if !self.settings.target.is_empty() {
            let target = Path::new(&self.settings.target);
            let destination = if validation.is_ok() {
                target.join(&self.folder_name)
            } else {
                target.to_path_buf()
            };
            ui.label(import_collection_hint(
                &destination,
                &self.settings.collection,
            ));
        }
        if let Err(e) = &validation
            && !self.folder_name.is_empty()
        {
            ui.label(RichText::new(e.to_string()).small().color(theme::WARM));
        }
    }

    fn import_options(&mut self, ui: &mut egui::Ui) {
        for (ext, count) in &self.import_cache.counts {
            ui.label(format!("{ext}/ · {}", plural(*count, "Datei", "Dateien")));
        }
        if ui
            .checkbox(&mut self.settings.dng, "NEF zusätzlich als DNG")
            .changed()
        {
            self.save();
        }
        if self.settings.dng {
            ui.label(
                RichText::new("DNGs liegen direkt im neuen Ordner. Adobe Converter erforderlich.")
                    .small()
                    .weak(),
            );
        }
        ui.separator();
        if ui
            .checkbox(
                &mut self.settings.skip_imported,
                "Bereits importierte Aufnahmen überspringen",
            )
            .changed()
        {
            self.save();
        }
        ui.label(
            RichText::new("Bei vorhandenem Zielindex wird vor dem Kopieren mit ExifTool geprüft.")
                .small()
                .weak(),
        );
    }

    fn import_action(&mut self, ui: &mut egui::Ui, selected_files: &[SourceFile]) {
        ui.label(
            RichText::new(format!(
                "{} ausgewählt · {}",
                plural(selected_files.len(), "Datei", "Dateien"),
                human_size(self.import_cache.bytes)
            ))
            .strong(),
        );
        // Festlegen ist immer möglich; die Warteschlange arbeitet die Imports nacheinander ab.
        let valid = files::validate_folder(&self.folder_name).is_ok();
        let missing = if selected_files.is_empty() {
            Some("Wähle mindestens einen Tag für den Import.")
        } else if self.settings.target.is_empty() {
            Some("Wähle einen Zielordner.")
        } else if !valid {
            Some("Gib einen gültigen Namen für den neuen Unterordner ein.")
        } else {
            None
        };
        if valid && !self.settings.target.is_empty() {
            let destination = Path::new(&self.settings.target).join(&self.folder_name);
            ui.add(egui::Label::new(display_path(&destination.to_string_lossy())).wrap());
        }
        if let Some(hint) = missing {
            ui.label(hint);
        }
        if theme::primary(ui, "Sicher importieren", missing.is_none()) {
            self.queue_import();
        }
        let pending = self.imports_pending();
        if pending > 0 {
            ui.label(
                RichText::new(format!(
                    "Warteschlange: {} · unter Aufgaben sichtbar",
                    plural(pending, "Import", "Imports")
                ))
                .small()
                .weak(),
            );
        }
    }
    pub(super) fn source_gallery(&mut self, ui: &mut egui::Ui, files: &[SourceFile]) {
        // Abstand und Scrollleiste einrechnen, sonst wird die letzte Spalte abgeschnitten.
        let gap = ui.spacing().item_spacing.x;
        let usable = ui.available_width() - ui.spacing().scroll.allocated_width();
        let columns = ((usable + gap) / (self.zoom + gap)).floor().max(1.0) as usize;
        // Die Kacheln nehmen die Restbreite auf; `zoom` ist die Mindestbreite.
        let tile = ((usable + gap) / columns as f32 - gap).max(self.zoom);
        let rows = files.len().div_ceil(columns);
        let height = tile * 0.72 + 45.0;
        egui::ScrollArea::vertical()
            .id_salt("source-gallery")
            .auto_shrink([false, false])
            .show_rows(ui, height, rows, |ui, range| {
                for row in range {
                    ui.horizontal(|ui| {
                        for file in files.iter().skip(row * columns).take(columns) {
                            ui.vertical(|ui| {
                                let request = PreviewRequest {
                                    root: Some(PathBuf::from(&self.settings.source)),
                                    path: file.path.clone(),
                                    orientation: 1,
                                    crop: None,
                                    edge: 320,
                                    generation: 0,
                                };
                                let response = self.thumbnails.image(
                                    ui,
                                    request,
                                    &self.settings.exiftool,
                                    egui::vec2(tile, tile * 0.72),
                                );
                                if response.clicked() {
                                    self.source_preview = Some(file.path.clone());
                                    self.large = true;
                                }
                                response.on_hover_text(file.path.display().to_string());
                                ui.add_sized(
                                    [tile, 25.0],
                                    egui::Label::new(
                                        file.path.file_name().unwrap_or_default().to_string_lossy(),
                                    )
                                    .truncate(),
                                );
                            });
                        }
                    });
                }
            });
    }
}
