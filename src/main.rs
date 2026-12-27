#![cfg_attr(all(windows,not(debug_assertions)), windows_subsystem="windows")]
mod pattern;
mod profile;
mod rewards;
#[cfg(all(windows,target_pointer_width="64"))] mod windows;
#[cfg(all(windows,target_pointer_width="64"))] mod engine;

#[cfg(all(windows,target_pointer_width="64"))]
mod gui {
    use super::{engine::{Engine,Report},profile,rewards::Multipliers};
    use eframe::egui;
    use std::{fs,path::PathBuf,sync::mpsc::{self,Sender,Receiver,RecvTimeoutError},thread,time::{Duration,Instant}};
    enum Command{Connect,Apply(Multipliers),Stop,Disconnect,Exit}
    enum Event{State(Report),Notice(String)}
    fn worker(rx:Receiver<Command>,tx:Sender<Event>){
        let mut engine:Option<Engine>=None;
        let mut last_scan=Instant::now();
        let mut last_report=Instant::now();
        loop{
            match rx.recv_timeout(Duration::from_millis(100)){
                Ok(Command::Exit)|Err(RecvTimeoutError::Disconnected)=>{break;}
                Ok(Command::Connect)=>{
                    if let Some(mut e)=engine.take(){e.stop();}
                    let _=tx.send(Event::Notice("Verificando el ejecutable y buscando firmas. Puede demorar unos segundos.".into()));
                    match Engine::connect(){
                        Ok(mut e)=>{
                            match e.tick(true){
                                Ok(())=>{let _=tx.send(Event::State(e.report()));engine=Some(e);}
                                Err(err)=>{e.stop();let _=tx.send(Event::State(Report{message:err,..Default::default()}));}
                            }
                        }
                        Err(err)=>{let _=tx.send(Event::State(Report{message:err,..Default::default()}));}
                    }
                }
                Ok(Command::Apply(m))=>{
                    if let Some(e)=engine.as_mut(){
                        match e.set(m){Ok(())=>{let _=tx.send(Event::State(e.report()));}Err(err)=>{let _=tx.send(Event::Notice(err));}}
                    }
                }
                Ok(Command::Stop)=>{
                    if let Some(e)=engine.as_mut(){e.stop();let _=tx.send(Event::State(e.report()));}
                }
                Ok(Command::Disconnect)=>{
                    let mut r=Report::default();
                    if let Some(mut e)=engine.take(){
                        e.stop();r=e.report();
                    }
                    r.connected=false;r.active=Multipliers::default();r.requested=Multipliers::default();
                    r.message=if r.restoration_uncertain{"Desconectado; hubo conflictos de restauración. Cerrá el juego antes de una nueva prueba.".into()}else{"Desconectado.".into()};
                    let _=tx.send(Event::State(r));
                }
                Err(RecvTimeoutError::Timeout)=>{}
            }
            if let Some(e)=engine.as_mut(){
                let scan=last_scan.elapsed()>=Duration::from_millis(400);
                if scan{last_scan=Instant::now();}
                if let Err(err)=e.tick(scan){
                    e.stop();
                    let mut r=e.report();r.connected=false;r.message=err;
                    r.active=Multipliers::default();r.requested=Multipliers::default();
                    let _=tx.send(Event::State(r));engine=None;
                }else if last_report.elapsed()>=Duration::from_millis(400){
                    let _=tx.send(Event::State(e.report()));last_report=Instant::now();
                }
            }
        }
        if let Some(mut e)=engine.take(){e.stop();}
    }
    #[derive(Clone,Copy)]
    struct Selection{enabled:bool,value:u32}
    impl Selection{
        fn multiplier(self)->u32{if self.enabled{self.value}else{1}}
        fn new(value:u32,enabled:bool)->Self{Self{value:value.clamp(1,100),enabled}}
    }
    fn config_path()->Option<PathBuf>{std::env::var_os("APPDATA").map(|p|PathBuf::from(p).join("ResonanceTrainer").join("settings.txt"))}
    fn load()->[Selection;3]{
        let mut result=[Selection::new(2,false);3];
        if let Some(text)=config_path().and_then(|p|fs::read_to_string(p).ok()){
            for (i,line) in text.lines().take(3).enumerate(){
                if let Some((a,b))=line.split_once(' '){
                    if let Ok(v)=a.parse::<u32>(){result[i]=Selection::new(v,b=="1");}
                }
            }
        }
        result
    }
    fn save(s:[Selection;3])->Result<(),String>{
        let path=config_path().ok_or("No se encontró APPDATA")?;
        fs::create_dir_all(path.parent().ok_or("Ruta inválida")?).map_err(|e|e.to_string())?;
        let text=s.iter().map(|x|format!("{} {}\n",x.value,if x.enabled{1}else{0})).collect::<Vec<_>>().concat();
        fs::write(path,text).map_err(|e|e.to_string())
    }
    struct App{
        tx:Sender<Command>,rx:Receiver<Event>,worker:Option<thread::JoinHandle<()>>,
        report:Report,selection:[Selection;3],notice:String,accepted:bool,busy:bool,
    }
    impl App{
        fn new(cc:&eframe::CreationContext<'_>)->Self{
            let mut visuals=egui::Visuals::dark();
            visuals.panel_fill=egui::Color32::from_rgb(20,25,34);
            visuals.widgets.active.bg_fill=egui::Color32::from_rgb(73,108,165);
            visuals.widgets.hovered.bg_fill=egui::Color32::from_rgb(55,76,111);
            cc.egui_ctx.set_visuals(visuals);
            cc.egui_ctx.set_pixels_per_point(1.15);
            let (tx,commands)=mpsc::channel();let (events,rx)=mpsc::channel();
            let worker=thread::spawn(move||worker(commands,events));
            Self{tx,rx,worker:Some(worker),report:Report::default(),selection:load(),notice:"Abrí el juego y elegí Detectar.".into(),accepted:false,busy:false}
        }
        fn multipliers(&self)->Multipliers{
            Multipliers{exp:self.selection[0].multiplier(),gil:self.selection[1].multiplier(),mrp:self.selection[2].multiplier()}
        }
        fn command(&mut self,c:Command){if self.tx.send(c).is_err(){self.notice="El motor no está disponible. Reiniciá el trainer.".into();self.busy=false;}}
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
    }
    impl eframe::App for App{
        fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
            while let Ok(e)=self.rx.try_recv(){
                match e{
                    Event::State(r)=>{if !r.connected{self.accepted=false;}self.report=r;self.busy=false;}
                    Event::Notice(s)=>{self.notice=s;}
                }
            }
            ctx.request_repaint_after(Duration::from_millis(150));
            egui::CentralPanel::default().show(ctx,|ui|{
                egui::ScrollArea::vertical().show(ui,|ui|{
                    ui.heading(egui::RichText::new("Resonance Trainer").size(28.0).strong());
                    ui.label(egui::RichText::new(format!("v0.3.1 · Steam · Build {} · Windows x64",profile::BUILD)).color(egui::Color32::LIGHT_BLUE));
                    ui.add_space(12.0);
                    ui.group(|ui|{
                        let c=if self.report.connected{egui::Color32::LIGHT_GREEN}else{egui::Color32::YELLOW};
                        ui.colored_label(c,if self.report.connected{"Juego identificado · hash y firmas verificados"}else{"Sin conexión"});
                        if self.report.connected{ui.small(format!("PID {} | Módulo 0x{:X}",self.report.pid,self.report.base));}
                        ui.horizontal(|ui|{
                            if ui.add_enabled(!self.busy&&!self.report.connected,egui::Button::new("Detectar juego")).clicked(){
                                self.busy=true;self.accepted=false;self.command(Command::Connect);
                            }
                            if ui.add_enabled(self.report.connected,egui::Button::new("Desconectar")).clicked(){self.command(Command::Disconnect);}
                            if self.busy{ui.spinner();}
                        });
                    });
                    ui.add_space(10.0);
                    ui.heading("Multiplicadores de batalla");
                    Self::row(ui,"Experiencia (EXP)",&mut self.selection[0],self.report.active.exp,self.report.requested.exp);
                    Self::row(ui,"Dinero (Gil)",&mut self.selection[1],self.report.active.gil,self.report.requested.gil);
                    Self::row(ui,"Maestría (MRP)",&mut self.selection[2],self.report.active.mrp,self.report.requested.mrp);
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
                    ui.checkbox(&mut self.accepted,"Hice una copia del guardado y acepto probar esta build experimental.");
                    let m=self.multipliers();
                    let can_apply=self.report.connected&&self.accepted;
                    ui.horizontal(|ui|{
                        let apply=egui::Button::new(egui::RichText::new("Aplicar / actualizar").strong())
                            .fill(egui::Color32::from_rgb(44,101,159));
                        if ui.add_enabled(can_apply,apply).clicked(){
                            self.notice="Solicitud enviada. Cada canal espera su propia validación.".into();
                            self.command(Command::Apply(m));
                        }
                        if ui.add_enabled(self.report.connected,egui::Button::new("Desactivar todo")).clicked(){
                            self.notice="Cancelando solicitudes pendientes y restaurando valores.".into();
                            self.command(Command::Stop);
                        }
                        if ui.button("Guardar ajustes").clicked(){
                            self.notice=match save(self.selection){Ok(())=>"Preferencias guardadas; no se activan al iniciar.".into(),Err(e)=>e};
                        }
                    });
                    if !self.report.connected{
                        ui.small("Para habilitar Aplicar, detectá el juego primero.");
                    }else if !self.accepted{
                        ui.small("Para habilitar Aplicar, marcá la casilla de copia del guardado.");
                    }else{
                        ui.small("Podés aplicar fuera de combate. EXP y Gil esperan una unidad validada; MRP espera su coeficiente válido.");
                    }
                    ui.separator();
                    ui.label(format!("Escrituras realizadas: {}",self.report.writes));
                    ui.label(&self.report.message);
                    if !self.notice.is_empty(){ui.small(&self.notice);}
                    if self.report.restoration_uncertain{ui.colored_label(egui::Color32::YELLOW,"Restauración no confirmada: cerrá el juego y revisá tu guardado de prueba.");}
                    ui.small("No cambies dificultad ni uses otros trainers mientras esté activo. Desactivá y desconectá antes de salir. No modifica el ejecutable en disco.");
                });
            });
        }
    }
    impl Drop for App{
        fn drop(&mut self){let _=self.tx.send(Command::Exit);if let Some(handle)=self.worker.take(){let _=handle.join();}}
    }
    pub fn run()->eframe::Result<()>{
        let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([660.0,650.0]).with_min_inner_size([570.0,500.0]),..Default::default()};
        eframe::run_native("Resonance Trainer",options,Box::new(|cc|Ok(Box::new(App::new(cc)))))
    }
}

#[cfg(all(windows,target_pointer_width="64"))]
fn main()->eframe::Result<()>{gui::run()}
#[cfg(not(all(windows,target_pointer_width="64")))]
fn main(){eprintln!("Resonance Trainer requiere Windows de 64 bits.");}
