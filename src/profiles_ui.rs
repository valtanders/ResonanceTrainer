//! The profile editor deals exclusively with the visual selection and local
//! profile file. It has no command sender and cannot activate the engine.
use crate::{
    i18n::{message, tr},
    saved_profiles::{ProfileBook, MAX_NAME_CHARS, MAX_PROFILES},
    settings::{self, Preferences},
    theme as t,
};
use eframe::egui;

pub struct ProfileEditor {
    book: ProfileBook,
    selected: Option<usize>,
    name: String,
    confirm_delete: bool,
    load_failed: bool,
    notice: String,
    error: bool,
    transfer_path: String,
}

impl ProfileEditor {
    pub fn new() -> Self {
        let mut editor = Self {
            book: ProfileBook::default(), selected: None, name: String::new(),
            confirm_delete: false, load_failed: false, notice: String::new(), error: false,
            transfer_path: settings::app_dir().map(|p|p.join("profiles-export.txt").to_string_lossy().into_owned()).unwrap_or_default(),
        };
        editor.reload();
        editor
    }

    fn feedback(&mut self, result: Result<(), String>, success: &str) {
        match result {
            Ok(()) => { self.notice = success.into(); self.error = false; }
            Err(e) => { self.notice = e; self.error = true; }
        }
    }

    fn reload(&mut self) {
        match ProfileBook::load() {
            Ok(book) => {
                self.book = book;
                self.selected = None;
                self.name.clear();
                self.confirm_delete = false;
                self.load_failed = false;
                self.notice.clear();
                self.error = false;
            }
            Err(e) => {
                self.load_failed = true;
                self.feedback(Err(e), "");
            }
        }
    }

    // Commit the changed in-memory collection only after successful storage.
    fn commit(&mut self, candidate: ProfileBook, selected: Option<usize>, success: &str) {
        match candidate.save() {
            Ok(()) => {
                self.book = candidate;
                self.selected = selected;
                self.name = selected.map(|i| self.book.entries()[i].name.clone()).unwrap_or_default();
                self.confirm_delete = false;
                self.feedback(Ok(()), success);
            }
            Err(e) => self.feedback(Err(e), ""),
        }
    }

    fn transfer_path(&self) -> Result<std::path::PathBuf, String> {
        let raw=self.transfer_path.trim();
        let raw=raw.strip_prefix('"').and_then(|s|s.strip_suffix('"')).unwrap_or(raw);
        let path = std::path::PathBuf::from(raw);
        if !path.is_absolute() || self.transfer_path.chars().any(char::is_control) {
            return Err("Ingresá una ruta absoluta válida.".into());
        }
        Ok(path)
    }

    fn export_profiles(&mut self) {
        let result = self.transfer_path().and_then(|path| self.book.export_to(&path));
        self.feedback(result, "Perfiles exportados correctamente.");
    }

    fn import_profiles(&mut self) {
        let result = self.transfer_path().and_then(|path| self.book.import_from(&path));
        match result {
            Ok((_,0)) => self.feedback(Ok(()), "No hay perfiles nuevos para importar."),
            Ok((candidate,count)) => {
                let notice=format!("Perfiles importados: {count}. No se modifica la selección.");
                self.commit(candidate,self.selected,&notice);
            }
            Err(e) => self.feedback(Err(e),""),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, preferences: &mut Preferences) {
        let lang = preferences.language;
        egui::CollapsingHeader::new(tr(lang, "Perfiles personalizados"))
            .id_salt("saved_profiles")
            .show(ui, |ui| {
                if self.load_failed {
                    ui.colored_label(t::AMBER, message(lang, &self.notice));
                    t::muted(ui, tr(lang, "No se sobrescribirá el archivo de perfiles. Revisalo antes de reintentar."));
                    if ui.button(tr(lang, "Reintentar lectura")).clicked() { self.reload(); }
                    return;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr(lang, "Perfil guardado:"));
                    let old = self.selected;
                    let title = self.selected
                        .and_then(|i| self.book.entries().get(i))
                        .map(|p| p.name.as_str())
                        .unwrap_or(tr(lang, "Ninguno"));
                    // Choosing an entry never loads it automatically.
                    egui::ComboBox::from_id_salt("saved_profile_choice")
                        .selected_text(title)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.selected, None, tr(lang, "Ninguno"));
                            for (i, p) in self.book.entries().iter().enumerate() {
                                ui.selectable_value(&mut self.selected, Some(i), p.name.as_str());
                            }
                        });
                    if old != self.selected {
                        self.name = self.selected.map(|i| self.book.entries()[i].name.clone()).unwrap_or_default();
                        self.confirm_delete = false;
                        self.notice.clear();
                    }
                    if ui.add_enabled(self.selected.is_some(), egui::Button::new(tr(lang, "Cargar perfil"))).clicked() {
                        if let Some(i) = self.selected {
                            let result = self.book.select(i, preferences);
                            self.feedback(result, "Perfil cargado. Pulsá Aplicar para activarlo.");
                        }
                    }
                });
                if let Some(p) = self.selected.and_then(|i| self.book.entries().get(i)) {
                    let [exp, gil, mrp] = p.selection;
                    // Show effective values, retaining disabled values in the
                    // data model so they can be edited after loading.
                    t::muted(ui, message(lang, &format!("Perfil guardado: EXP ×{} · Gil ×{} · PD ×{}", exp.multiplier(), gil.multiplier(), mrp.multiplier())));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(tr(lang, "Nombre:"));
                    ui.add(egui::TextEdit::singleline(&mut self.name).char_limit(MAX_NAME_CHARS).desired_width(160.0));
                    t::muted(ui, format!("{}/{}", self.book.entries().len(), MAX_PROFILES));
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(self.book.entries().len() < MAX_PROFILES, egui::Button::new(tr(lang, "Guardar como nuevo"))).clicked() {
                        let mut candidate = self.book.clone();
                        match candidate.add(&self.name, preferences.selection) {
                            Ok(i) => self.commit(candidate, Some(i), "Perfil guardado. No modifica recompensas."),
                            Err(e) => self.feedback(Err(e), ""),
                        }
                    }
                    if ui.add_enabled(self.selected.is_some(), egui::Button::new(tr(lang, "Actualizar valores"))).clicked() {
                        if let Some(i) = self.selected {
                            let mut candidate = self.book.clone();
                            match candidate.update_values(i, preferences.selection) {
                                Ok(()) => self.commit(candidate, Some(i), "Perfil actualizado. No modifica recompensas."),
                                Err(e) => self.feedback(Err(e), ""),
                            }
                        }
                    }
                    if ui.add_enabled(self.selected.is_some(), egui::Button::new(tr(lang, "Renombrar perfil"))).clicked() {
                        if let Some(i) = self.selected {
                            let mut candidate = self.book.clone();
                            match candidate.rename(i, &self.name) {
                                Ok(()) => self.commit(candidate, Some(i), "Perfil renombrado. Los valores guardados no cambian."),
                                Err(e) => self.feedback(Err(e), ""),
                            }
                        }
                    }
                    if ui.add_enabled(self.selected.is_some(), egui::Button::new(tr(lang, "Eliminar perfil"))).clicked() {
                        self.confirm_delete = true;
                    }
                });
                if self.confirm_delete {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr(lang, "¿Eliminar el perfil seleccionado?"));
                        if ui.add(t::danger(tr(lang, "Confirmar eliminación"))).clicked() {
                            if let Some(i) = self.selected {
                                let mut candidate = self.book.clone();
                                match candidate.remove(i) {
                                    Ok(()) => self.commit(candidate, None, "Perfil eliminado. La selección actual no cambia."),
                                    Err(e) => self.feedback(Err(e), ""),
                                }
                            }
                        }
                        if ui.button(tr(lang, "Cancelar")).clicked() { self.confirm_delete = false; }
                    });
                }
                egui::CollapsingHeader::new(tr(lang, "Importar / exportar perfiles"))
                    .id_salt("profile_transfer")
                    .show(ui,|ui|{
                        ui.label(tr(lang, "Ruta absoluta del archivo:"));
                        let width=ui.available_width();
                        ui.add(egui::TextEdit::singleline(&mut self.transfer_path).desired_width(width));
                        ui.horizontal_wrapped(|ui|{
                            if ui.button(tr(lang,"Exportar perfiles")).clicked(){self.export_profiles();}
                            if ui.button(tr(lang,"Importar perfiles")).clicked(){self.import_profiles();}
                        });
                        t::muted(ui,tr(lang,"Exportar crea un archivo nuevo. Importar combina perfiles sin reemplazar los existentes; un conflicto cancela la operación."));
                    });
                if !self.notice.is_empty() {
                    if self.error { ui.colored_label(t::AMBER, message(lang, &self.notice)); }
                    else { t::muted(ui, message(lang, &self.notice)); }
                }
                t::muted(ui, tr(lang, "Guardar o cargar un perfil sólo afecta las preferencias; Aplicar sigue siendo necesario."));
            });
    }
}
