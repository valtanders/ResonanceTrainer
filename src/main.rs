#![cfg_attr(all(windows,not(debug_assertions)), windows_subsystem="windows")]
mod pattern;
mod profile;
mod rewards;
mod settings;
mod reconnect;
mod diagnostics;
#[cfg(all(windows,target_pointer_width="64"))] mod windows;
#[cfg(all(windows,target_pointer_width="64"))] mod engine;
#[cfg(all(windows,target_pointer_width="64"))] mod session;

#[cfg(all(windows,target_pointer_width="64"))]
mod gui {
    use super::{engine::Report,profile,rewards::scale_rate,settings::{self,Preferences,Selection,PRESETS},diagnostics,session::{Command,Event,worker}};
    use eframe::egui;
    use std::{sync::mpsc::{self,Sender,Receiver},thread,time::{Duration,Instant}};
    const SAVE_DELAY:Duration=Duration::from_millis(600);
    const SAVE_RETRY:Duration=Duration::from_secs(5);

    struct App{
        tx:Sender<Command>,rx:Receiver<Event>,worker:Option<thread::JoinHandle<()>>,
        report:Report,preferences:Preferences,notice:String,accepted:bool,busy:bool,
        polling:bool,session:u64,dirty:bool,last_change:Instant,last_save_attempt:Option<Instant>,
        save_status:String,log_error:String,
    }
    impl App{
        fn new(cc:&eframe::CreationContext<'_>)->Self{
            let mut visuals=egui::Visuals::dark();
            visuals.panel_fill=egui::Color32::from_rgb(20,25,34);
            visuals.widgets.active.bg_fill=egui::Color32::from_rgb(73,108,165);
            visuals.widgets.hovered.bg_fill=egui::Color32::from_rgb(55,76,111);
            cc.egui_ctx.set_visuals(visuals);
            cc.egui_ctx.set_pixels_per_point(1.15);
            let (preferences,save_status)=match settings::load(){
                Ok(p)=>(p,"Preferencias cargadas; multiplicadores no activados.".to_owned()),
                Err(e)=>(Preferences::default(),e),
            };
            let (tx,commands)=mpsc::channel();let (events,rx)=mpsc::channel();
            let auto_reconnect=preferences.auto_reconnect;
            let worker=thread::spawn(move||worker(commands,events,auto_reconnect));
            Self{tx,rx,worker:Some(worker),report:Report::default(),preferences,
                notice:"Abrí el juego y elegí Detectar.".into(),accepted:false,busy:false,
                polling:false,session:0,dirty:false,last_change:Instant::now(),last_save_attempt:None,
                save_status,log_error:String::new()}
        }
        fn command(&mut self,c:Command){
            if self.tx.send(c).is_err(){
                self.notice="El motor no está disponible. Reiniciá el trainer.".into();self.busy=false;
            }
        }
        fn poll_events(&mut self){
            while let Ok(e)=self.rx.try_recv(){
                match e{
                    Event::State{session,report}=>{
                        if !report.connected||self.session!=session{self.accepted=false;}
                        self.session=session;self.report=report;
                    }
                    Event::Search{polling,busy}=>{self.polling=polling;self.busy=busy;}
                    Event::Notice(s)=>{self.notice=s;}
                    Event::LogError(s)=>{self.log_error=s;}
                }
            }
        }
        fn mark_changed(&mut self){
            self.dirty=true;
            self.last_change=Instant::now();
            self.last_save_attempt=None;
            self.save_status="Guardando preferencias…".into();
        }
        fn save_preferences(&mut self){
            self.last_save_attempt=Some(Instant::now());
            match settings::save(self.preferences){
                Ok(())=>{self.dirty=false;self.save_status="Preferencias guardadas automáticamente.".into();}
                Err(e)=>{self.dirty=true;self.save_status=e;}
            }
        }
        fn save_if_due(&mut self){
            if self.dirty&&self.last_change.elapsed()>=SAVE_DELAY
                &&self.last_save_attempt.map_or(true,|last|last.elapsed()>=SAVE_RETRY){
                self.save_preferences();
            }
        }
        fn row(ui:&mut egui::Ui,label:&str,s:&mut Selection,current:u32,requested:u32){
            ui.horizontal(|ui|{
                ui.checkbox(&mut s.enabled,label);
                ui.add_enabled(s.enabled,egui::Slider::new(&mut s.value,1..=100).suffix("x"));
                if requested!=current{
                    ui.colored_label(egui::Color32::YELLOW,format!("En espera: {requested}x"));
                }else if current>1{
                    ui.colored_label(egui::Color32::LIGHT_GREEN,format!("Activo: {current}x"));
                }else{ui.label("Activo: 1x");}
            });
        }
        fn open_log(&mut self){
            match diagnostics::path(){
                Some(path) if path.is_file()=>{
                    if let Err(e)=std::process::Command::new("notepad.exe").arg(&path).spawn(){
                        self.notice=format!("No se pudo abrir el registro: {e}");
                    }
                }
                Some(path)=>self.notice=format!("El registro todavía no existe: {}",path.display()),
                None=>self.notice="No se encontró APPDATA para el registro.".into(),
            }
        }
    }
    impl eframe::App for App{
        fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
            self.poll_events();
            ctx.request_repaint_after(Duration::from_millis(150));
            let before=self.preferences;
            egui::CentralPanel::default().show(ctx,|ui|{
                egui::ScrollArea::vertical().show(ui,|ui|{
                    ui.heading(egui::RichText::new("Resonance Trainer").size(28.0).strong());
                    ui.label(egui::RichText::new(format!("v{} · Steam · Build {} · Windows x64",env!("CARGO_PKG_VERSION"),profile::BUILD)).color(egui::Color32::LIGHT_BLUE));
                    ui.add_space(12.0);
                    ui.group(|ui|{
                        let c=if self.report.connected{egui::Color32::LIGHT_GREEN}else{egui::Color32::YELLOW};
                        let connection_label=if self.report.connected{"Juego identificado · hash y firmas verificados"}
                            else if self.busy{"Validando juego…"}
                            else if self.polling{"Esperando juego / reconexión"}
                            else{"Sin conexión"};
                        ui.colored_label(c,connection_label);
                        if self.report.connected{ui.small(format!("PID {} | Módulo 0x{:X} | Sesión {}",self.report.pid,self.report.base,self.session));}
                        ui.horizontal(|ui|{
                            if ui.add_enabled(!self.busy&&!self.report.connected,egui::Button::new("Detectar juego")).clicked(){
                                self.busy=true;self.accepted=false;self.command(Command::Connect);
                            }
                            if ui.add_enabled(self.report.connected||self.polling||self.busy,egui::Button::new(if self.report.connected{"Desconectar"}else{"Cancelar búsqueda"})).clicked(){
                                self.command(Command::Disconnect);
                            }
                            if self.busy{ui.spinner();}
                        });
                        ui.checkbox(&mut self.preferences.auto_reconnect,"Reconexión automática");
                        ui.small("Reconecta al reiniciar el juego después de Detectar. Nunca reactiva las modificaciones automáticamente.");
                    });
                    ui.add_space(10.0);
                    ui.heading("Multiplicadores de batalla");
                    ui.horizontal_wrapped(|ui|{
                        ui.label("Perfiles rápidos:");
                        for value in PRESETS{
                            if ui.button(format!("{value}x")).clicked(){
                                self.preferences.preset(value);
                                self.notice=format!("Perfil {value}x seleccionado para los tres canales. Pulsá Aplicar para activarlo.");
                            }
                        }
                        if ui.button("1x").clicked(){
                            self.preferences.preset(1);
                            self.notice="Perfil normal seleccionado. Pulsá Aplicar o Desactivar todo para restaurar.".into();
                        }
                    });
                    Self::row(ui,"Experiencia (EXP)",&mut self.preferences.selection[0],self.report.active.exp,self.report.requested.exp);
                    Self::row(ui,"Dinero (Gil)",&mut self.preferences.selection[1],self.report.active.gil,self.report.requested.gil);
                    Self::row(ui,"Maestría (MRP)",&mut self.preferences.selection[2],self.report.active.mrp,self.report.requested.mrp);
                    if let Some(base)=self.report.rate{
                        let selected=self.preferences.multipliers().mrp;
                        let target=scale_rate(base,selected);
                        if base*selected as f32>100.0{
                            ui.colored_label(egui::Color32::YELLOW,format!("Límite MRP: coeficiente máximo 100 (aprox. {:.2}x real en esta dificultad).",target/base));
                        }
                    }
                    ui.add_space(6.0);
                    ui.group(|ui|{
                        ui.strong("Comprobación de solo lectura");
                        ui.label(format!("Clase de combate: {} · Enemigos identificados: {}",if self.report.class_found{"resuelta"}else{"pendiente"},self.report.enemies));
                        if self.report.examples.is_empty(){ui.small("Entrá en un combate para ver las recompensas base por enemigo.");}
                        for (i,(exp,gil)) in self.report.examples.iter().take(5).enumerate(){
                            ui.small(format!("Enemigo {} · EXP {} · Gil {}",i+1,exp,gil));
                        }
                        ui.label(match self.report.rate{Some(v)=>format!("Coeficiente MRP original: {v:.3}"),None=>"Coeficiente MRP: aún no validado".into()});
                        if !self.report.rate_supported && self.report.connected{ui.colored_label(egui::Color32::YELLOW,"Firma MRP ausente, ambigua o fila invalidada: MRP bloqueado.");}
                    });
                    ui.add_enabled(self.report.connected,egui::Checkbox::new(&mut self.accepted,"Hice una copia del guardado y acepto probar esta build."));
                    let m=self.preferences.multipliers();
                    let can_apply=self.report.connected&&self.accepted&&!self.busy;
                    ui.horizontal_wrapped(|ui|{
                        let apply=egui::Button::new(egui::RichText::new("Aplicar / actualizar").strong())
                            .fill(egui::Color32::from_rgb(44,101,159));
                        if ui.add_enabled(can_apply,apply).clicked(){
                            self.notice="Solicitud enviada. Cada canal espera su propia validación.".into();
                            self.command(Command::Apply{session:self.session,multipliers:m});
                        }
                        if ui.add_enabled(self.report.connected,egui::Button::new("Desactivar todo")).clicked(){
                            self.notice="Cancelando solicitudes pendientes y restaurando valores.".into();
                            self.command(Command::Stop);
                        }
                        if ui.button("Guardar ahora").clicked(){self.save_preferences();}
                    });
                    if !self.report.connected{ui.small("Para habilitar Aplicar, detectá el juego primero.");}
                    else if !self.accepted{ui.small("Para habilitar Aplicar, confirmá la copia del guardado para esta sesión.");}
                    else{ui.small("Podés aplicar fuera de combate. Las fuentes se validan individualmente.");}
                    ui.separator();
                    ui.label(format!("Escrituras realizadas: {}",self.report.writes));
                    ui.label(&self.report.message);
                    if !self.notice.is_empty(){ui.small(&self.notice);}
                    if self.report.restoration_uncertain{ui.colored_label(egui::Color32::YELLOW,"Restauración no confirmada: cerrá el juego y revisá tu guardado de prueba.");}
                    ui.small(&self.save_status);
                    if !self.log_error.is_empty(){ui.colored_label(egui::Color32::YELLOW,&self.log_error);}
                    ui.horizontal(|ui|{
                        if ui.button("Abrir registro de diagnóstico").clicked(){self.open_log();}
                    });
                    ui.small("No cambies dificultad ni uses otros trainers mientras esté activo. Desactivá y desconectá antes de salir. No modifica el ejecutable en disco.");
                });
            });
            if before!=self.preferences{
                if before.auto_reconnect!=self.preferences.auto_reconnect{
                    self.command(Command::Reconnect(self.preferences.auto_reconnect));
                }
                self.mark_changed();
            }
            self.save_if_due();
        }
    }
    impl Drop for App{
        fn drop(&mut self){
            if self.dirty{let _=settings::save(self.preferences);}
            let _=self.tx.send(Command::Exit);
            if let Some(handle)=self.worker.take(){let _=handle.join();}
        }
    }
    pub fn run()->eframe::Result<()>{
        let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([710.0,770.0]).with_min_inner_size([570.0,500.0]),..Default::default()};
        eframe::run_native("Resonance Trainer",options,Box::new(|cc|Ok(Box::new(App::new(cc)))))
    }
}

#[cfg(all(windows,target_pointer_width="64"))]
fn main()->eframe::Result<()>{gui::run()}
#[cfg(not(all(windows,target_pointer_width="64")))]
fn main(){eprintln!("Resonance Trainer requiere Windows de 64 bits.");}
