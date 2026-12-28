//! Manual update check, isolated from engine/session logic.
use crate::{branding, i18n::{Language,message,tr}, theme as t, updates::{self,UpdateOutcome}};
use eframe::egui;
use std::{sync::{Arc,atomic::{AtomicBool,Ordering},mpsc::{self,Receiver,TryRecvError}},thread};

#[derive(Default)]
pub struct UpdateChecker {
    pending: Option<Receiver<Result<UpdateOutcome,String>>>,
    result: Option<Result<UpdateOutcome,String>>,
    task: Option<(Arc<AtomicBool>,thread::JoinHandle<()>)>,
}
impl UpdateChecker {
    pub fn is_pending(&self)->bool{self.pending.is_some()}
    pub fn start(&mut self){
        if self.pending.is_some(){return;}
        let (tx,rx)=mpsc::channel();
        self.result=None;
        let cancel=Arc::new(AtomicBool::new(false));
        let signal=cancel.clone();
        match thread::Builder::new().name("resonance-update-check".into()).spawn(move||{
            let _=tx.send(updates::fetch(&signal));
        }){
            Ok(handle)=>{self.task=Some((cancel,handle));self.pending=Some(rx);},
            Err(e)=>self.result=Some(Err(format!("No se pudo iniciar la consulta: {e}"))),
        }
    }
    pub fn poll(&mut self){
        let Some(rx)=self.pending.as_ref() else{return;};
        let result=match rx.try_recv(){
            Ok(value)=>value,
            Err(TryRecvError::Empty)=>return,
            Err(TryRecvError::Disconnected)=>Err("La consulta de versiones se interrumpió.".into()),
        };
        self.pending=None;
        if let Some((_,handle))=self.task.take(){let _=handle.join();}
        self.result=Some(result);
    }
    pub fn show(&mut self,ui:&mut egui::Ui,lang:Language){
        ui.horizontal_wrapped(|ui|{
            if ui.add_enabled(self.pending.is_none(),egui::Button::new(tr(lang,"Buscar actualizaciones"))).clicked(){self.start();}
            if self.pending.is_some(){ui.spinner();}
        });
        if self.pending.is_some(){
            t::muted(ui,tr(lang,"Consultando GitHub…"));
        }
        match &self.result{
            Some(Ok(UpdateOutcome::Published(check))) if check.newer=>{
                t::status(ui,message(lang,&format!("Nueva versión disponible: v{}",check.latest)),t::GREEN);
                ui.hyperlink_to(tr(lang,"Versiones y descargas"),branding::RELEASES);
            }
            Some(Ok(UpdateOutcome::Published(check)))=>{
                t::muted(ui,message(lang,&format!("No hay una versión estable más reciente (publicada: v{}).",check.latest)));
            }
            Some(Ok(UpdateOutcome::NoPublicStableRelease))=>{
                t::muted(ui,tr(lang,"No hay una versión estable accesible públicamente (HTTP 404)."));
                t::muted(ui,tr(lang,"El repositorio puede ser privado o contener sólo versiones preliminares. Revisá Releases en tu navegador."));
                ui.hyperlink_to(tr(lang,"Abrir Releases en el navegador"),branding::RELEASES);
            }
            Some(Err(error))=>{ui.colored_label(t::AMBER,message(lang,error));}
            None=>{}
        }
        t::muted(ui,tr(lang,"Sólo consulta la Release pública de GitHub cuando lo solicitás; no descarga ni instala actualizaciones."));
    }
}

impl Drop for UpdateChecker{
    fn drop(&mut self){
        if let Some((cancel,handle))=self.task.take(){
            cancel.store(true,Ordering::Release);
            let _=handle.join();
        }
    }
}
