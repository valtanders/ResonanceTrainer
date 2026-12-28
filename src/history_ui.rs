//! Read-only presentation of records supplied by the session worker.
use crate::{history::{self, History}, i18n::{Language,message,tr}, theme as t};
use eframe::egui;

const PAGE_SIZE: usize=10;

#[derive(Default)]
pub struct HistoryPanel {
    history: History,
    error: String,
    loaded: bool,
    page: usize,
}
impl HistoryPanel {
    pub fn receive(&mut self,history:History,error:String){
        self.history=history;
        self.error=error;
        self.loaded=true;
        self.page=0;
    }
    pub fn show(&mut self,ui:&mut egui::Ui,lang:Language){
        t::panel().show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            egui::CollapsingHeader::new(tr(lang,"Historial de sesiones"))
                .id_salt("session_history")
                .show(ui,|ui|{
                    if !self.loaded {
                        t::muted(ui,tr(lang,"Cargando historial…"));
                        return;
                    }
                    if !self.error.is_empty(){
                        ui.colored_label(t::AMBER,message(lang,&self.error));
                        t::muted(ui,tr(lang,"El historial puede no estar guardado. Revisá el archivo local y reiniciá el trainer."));
                        if self.history.records().is_empty(){return;}
                    }
                    let totals=self.history.totals();
                    ui.horizontal_wrapped(|ui|{
                        ui.strong(message(lang,&format!("Sesiones finalizadas: {}",totals.sessions)));
                        ui.label(message(lang,&format!("Tiempo conectado: {}",history::duration_text(totals.seconds))));
                    });
                    ui.label(message(lang,&format!("Escrituras totales: {}",totals.writes)));
                    let [exp,gil,mrp]=totals.verified;
                    ui.label(message(lang,&format!("Verificadas EXP / Gil / PD: {exp} / {gil} / {mrp}")));
                    if totals.uncertain>0{
                        ui.colored_label(t::AMBER,message(lang,&format!("Sesiones con restauración incierta: {}",totals.uncertain)));
                    }
                    t::muted(ui,tr(lang,"Últimas 200 sesiones finalizadas. Incluye restauraciones; no mide batallas ni recompensas obtenidas."));
                    if self.history.records().is_empty(){
                        t::muted(ui,tr(lang,"Todavía no hay sesiones finalizadas registradas."));
                        return;
                    }
                    ui.separator();
                    let pages=self.history.records().len().div_ceil(PAGE_SIZE);
                    self.page=self.page.min(pages-1);
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(self.page>0,egui::Button::new(tr(lang,"Más recientes"))).clicked(){self.page-=1;}
                        ui.label(message(lang,&format!("Página {} de {}",self.page+1,pages)));
                        if ui.add_enabled(self.page+1<pages,egui::Button::new(tr(lang,"Más antiguas"))).clicked(){self.page+=1;}
                    });
                    for r in self.history.records().iter().rev().skip(self.page*PAGE_SIZE).take(PAGE_SIZE){
                        t::subtle().show(ui,|ui|{
                            ui.set_min_width(ui.available_width());
                            ui.horizontal_wrapped(|ui|{
                                ui.strong(history::utc_text(r.started));
                                t::muted(ui,history::duration_text(r.seconds));
                            });
                            ui.label(tr(lang,r.reason.label()));
                            ui.label(message(lang,&format!("Escrituras totales: {}",r.writes)));
                            let [exp,gil,mrp]=r.verified;
                            t::muted(ui,message(lang,&format!("Verificadas EXP / Gil / PD: {exp} / {gil} / {mrp}")));
                            if r.uncertain { t::status(ui,tr(lang,"Restauración incierta"),t::AMBER); }
                        });
                    }
                });
        });
    }
}
