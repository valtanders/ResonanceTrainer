#![cfg_attr(all(windows,not(debug_assertions)), windows_subsystem="windows")]
mod pattern;
mod profile;
mod rewards;
mod settings;
mod saved_profiles;
mod history;
mod updates;
#[cfg(all(windows,target_pointer_width="64"))] mod history_ui;
#[cfg(all(windows,target_pointer_width="64"))] mod update_ui;
#[cfg(all(windows,target_pointer_width="64"))] mod profiles_ui;
mod i18n;
mod hotkey_config;
mod hotkey_state;
mod reconnect;
mod session_view;
mod diagnostics;
#[cfg(all(windows,target_pointer_width="64"))] mod windows;
#[cfg(all(windows,target_pointer_width="64"))] mod instance;
#[cfg(all(windows,target_pointer_width="64"))] mod engine;
#[cfg(all(windows,target_pointer_width="64"))] mod session;
#[cfg(all(windows,target_pointer_width="64"))] mod theme;
#[cfg(all(windows,target_pointer_width="64"))] mod branding;
#[cfg(all(windows,target_pointer_width="64"))] mod hotkeys;
#[cfg(all(windows,target_pointer_width="64"))] mod window_toggle;

#[cfg(all(windows,target_pointer_width="64"))]
mod gui {
    use super::{theme as t,engine::Report,profile,rewards::scale_rate,settings::{self,Preferences,Selection,PRESETS},diagnostics,session::{Command,Event,worker},session_view::SessionView,hotkey_config::{HotkeyConfig,ACTION_LABELS,MOD_NAMES},hotkey_state::{self,Registration,Shared},hotkeys::Service};
    use super::{branding,profiles_ui::ProfileEditor,history_ui::HistoryPanel,update_ui::UpdateChecker,i18n::{Language,tr,message}};
    use eframe::egui;
    use raw_window_handle::{HasWindowHandle,RawWindowHandle};
    use std::{sync::mpsc::{self,Sender,Receiver,TryRecvError},thread,time::{Duration,Instant}};
    const FULL_SIZE:[f32;2]=[920.0,760.0];
    const COMPACT_SIZE:[f32;2]=[480.0,680.0];
    const SAVE_DELAY:Duration=Duration::from_millis(600);
    const SAVE_RETRY:Duration=Duration::from_secs(5);

    struct App{
        tx:Sender<Command>,rx:Receiver<Event>,worker:Option<thread::JoinHandle<()>>,
        report:Report,preferences:Preferences,notice:String,busy:bool,worker_failed:bool,
        polling:bool,session:SessionView,dirty:bool,last_change:Instant,last_save_attempt:Option<Instant>,
        save_status:String,log_error:String,
        hotkey_state:Shared,hotkey_service:Option<Service>,hotkey_draft:HotkeyConfig,
        hotkey_error:String,
        about_open:bool,about_icon:egui::TextureHandle,
        profiles:ProfileEditor,
        history:HistoryPanel,updates:UpdateChecker,
    }
    impl App{
        fn new(cc:&eframe::CreationContext<'_>,preferences:Preferences,save_status:String)->Self{
            t::install(&cc.egui_ctx);
            let about_icon=branding::texture(&cc.egui_ctx);
            let (tx,commands)=mpsc::channel();let (events,rx)=mpsc::channel();
            let auto_reconnect=preferences.auto_reconnect;
            let hotkey_state=hotkey_state::new_shared(preferences);
            let shared_for_worker=hotkey_state.clone();
            let worker=match thread::Builder::new().name("resonance-worker".into())
                .spawn(move||worker(commands,events,auto_reconnect,shared_for_worker)){
                Ok(handle)=>Some(handle),
                Err(error)=>{let _=diagnostics::append(&format!("WARN Worker: {error}"));None}
            };
            let hwnd=cc.window_handle().ok().and_then(|handle|match handle.as_raw(){
                RawWindowHandle::Win32(w)=>Some(w.hwnd.get()),_=>None,
            });
            let (hotkey_service,hotkey_error)=match Service::start(hotkey_state.clone(),tx.clone(),cc.egui_ctx.clone(),hwnd){
                Ok(service)=>(Some(service),String::new()),
                Err(err)=>(None,err),
            };
            Self{tx,rx,worker,report:Report::default(),preferences,
                notice:"Abrí el juego y elegí Detectar.".into(),busy:false,worker_failed:false,
                polling:false,session:SessionView::default(),dirty:false,last_change:Instant::now(),last_save_attempt:None,
                save_status,log_error:String::new(),hotkey_state,hotkey_service,
                hotkey_draft:preferences.hotkeys,hotkey_error,about_open:false,about_icon,
                profiles:ProfileEditor::new(),history:HistoryPanel::default(),updates:UpdateChecker::default()}
        }
        fn command(&mut self,c:Command){
            if self.worker_failed{return;}
            if self.tx.send(c).is_err(){self.worker_unavailable();}
        }
        fn worker_unavailable(&mut self){
            if self.worker_failed{return;}
            self.worker_failed=true;
            let uncertain=self.report.connected||self.report.restoration_uncertain;
            self.notice="El motor no está disponible. Reiniciá el trainer.".into();
            self.report=Report{restoration_uncertain:uncertain,message:self.notice.clone(),..Default::default()};
            self.busy=false;
            self.polling=false;
            self.session.invalidate();
        }
        fn poll_events(&mut self){
            if self.worker_failed{return;}
            loop{
                let e=match self.rx.try_recv(){
                    Ok(event)=>event,
                    Err(TryRecvError::Empty)=>break,
                    Err(TryRecvError::Disconnected)=>{self.worker_unavailable();break;}
                };
                match e{
                    Event::State{session,report}=>{
                        if self.session.receive(session,report.connected,Instant::now()){
                            self.report=report;
                        }
                    }
                    Event::Disconnected{session,report}=>{
                        if self.session.complete_disconnect(session,Instant::now()){
                            self.report=report;
                        }
                    }
                    Event::Search{polling,busy}=>{self.polling=polling;self.busy=busy;}
                    Event::Notice(s)=>{self.notice=s;}
                    Event::LogError(s)=>{self.log_error=s;}
                    Event::History{history,error}=>self.history.receive(history,error),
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
        fn reward_card(ui:&mut egui::Ui,lang:Language,label:&str,subtitle:&str,accent:egui::Color32,s:&mut Selection,current:u32,requested:u32,verified:u64,known:bool,connected:bool,compact:bool){
            // ID estable por canal. El valor numérico nunca comparte la fila
            // del slider, por lo que sus dígitos no modifican el recorrido.
            ui.push_id(label,|ui|{
                t::subtle().show(ui,|ui|{
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui|{
                        ui.label(egui::RichText::new(tr(lang,label)).color(accent).strong().size(16.0));
                        ui.checkbox(&mut s.enabled,tr(lang,"Habilitar"));
                    });
                    if !compact{t::muted(ui,tr(lang,subtitle));}
                    ui.horizontal(|ui|{
                        ui.label(tr(lang,"Elegido:"));
                        ui.add_enabled(s.enabled,egui::DragValue::new(&mut s.value)
                            .range(1..=100).prefix("×").speed(1.0));
                        if !s.enabled{t::muted(ui,tr(lang,"Efectivo ×1"));}
                    });
                    // Misma geometría durante el arrastre, sin campo de texto
                    // integrado, sin wrap ni ajuste 'inteligente' del valor.
                    ui.scope(|ui|{
                        ui.spacing_mut().slider_width=if compact{280.0}else{180.0};
                        let visuals=&mut ui.style_mut().visuals;
                        visuals.widgets.inactive.bg_fill=t::RAIL;
                        visuals.widgets.inactive.weak_bg_fill=t::RAIL;
                        visuals.widgets.noninteractive.bg_fill=t::RAIL;
                        visuals.widgets.noninteractive.weak_bg_fill=t::RAIL;
                        ui.add_enabled(s.enabled,egui::Slider::new(&mut s.value,1..=100)
                            .show_value(false).smart_aim(false).step_by(1.0));
                    });
                    if !connected{
                        t::status(ui,tr(lang,"Sin conexión · sin armar"),t::MUTED);
                    }else if !known{
                        t::status(ui,tr(lang,"Estado no confirmado"),t::MUTED);
                    }else if current>1{
                        t::status(ui,message(lang,&format!("Armado ×{current}")),t::GREEN);
                    }else{
                        t::status(ui,tr(lang,"Normal ×1"),t::MUTED);
                    }
                    // Una fila fija evita que la siguiente tarjeta cambie de
                    // posición cuando se aplica una solicitud o cambia su valor.
                    if !known{
                        t::muted(ui,tr(lang,"Sin estado de sesión actual"));
                    }else if requested!=current{
                        t::status(ui,message(lang,&format!("En espera ×{requested}")),t::AMBER);
                    }else if s.multiplier()!=requested{
                        t::muted(ui,tr(lang,"Selección sin aplicar"));
                    }else{
                        t::muted(ui,tr(lang,"Selección coincide con la solicitud"));
                    }
                    if known{t::muted(ui,message(lang,&format!("Escrituras verificadas: {verified}")));}
                    else{t::muted(ui,tr(lang,"Escrituras verificadas: —"));}
                });
            });
        }
        fn connection(&mut self,ui:&mut egui::Ui){
            let lang=self.preferences.language;
            t::panel().show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let fresh=self.session.fresh(Instant::now());
                let (label,color)=if self.session.disconnecting{("Desconectando…",t::AMBER)}
                    else if self.worker_failed{("Motor no disponible",t::AMBER)}
                    else if self.report.connected&&!fresh{("Motor sin reporte reciente",t::AMBER)}
                    else if self.report.connected{("Juego verificado",t::GREEN)}
                    else if self.busy{("Validando juego…",t::AMBER)}
                    else if self.polling{("Esperando juego / reconexión",t::CYAN)}
                    else{("Sin conexión",t::MUTED)};
                t::status(ui,tr(lang,label),color);
                if self.report.connected{
                    t::muted(ui,message(lang,&format!("Hash y firmas verificados · PID {} · Sesión {}",self.report.pid,self.session.id)));
                }
                ui.horizontal_wrapped(|ui|{
                    if ui.add_enabled(!self.worker_failed&&!self.busy&&!self.report.connected&&!self.session.disconnecting,egui::Button::new(tr(lang,"Detectar juego"))).clicked(){
                        self.busy=true;self.session.accepted=false;self.command(Command::Connect);
                    }
                    if ui.add_enabled(!self.session.disconnecting&&(self.report.connected||self.polling||self.busy),
                        egui::Button::new(if self.report.connected{tr(lang,"Desconectar")}else{tr(lang,"Cancelar búsqueda")})).clicked(){
                        self.session.begin_disconnect();
                        self.notice="Desconexión solicitada; esperando confirmación del motor.".into();
                        self.command(Command::Disconnect);
                    }
                    if self.busy{ui.spinner();}
                    ui.checkbox(&mut self.preferences.auto_reconnect,tr(lang,"Reconexión automática"))
                        .on_hover_text(tr(lang,"Vuelve a detectar el juego, sin reactivar multiplicadores."));
                });
            });
        }
        fn rewards(&mut self,ui:&mut egui::Ui){
            let lang=self.preferences.language;
            ui.heading(tr(lang,"Recompensas de batalla"));
            ui.horizontal_wrapped(|ui|{
                t::muted(ui,tr(lang,"Perfiles"));
                for value in PRESETS{
                    if ui.button(format!("×{value}")).clicked(){
                        self.preferences.preset(value);
                        self.notice=format!("Perfil ×{value} seleccionado. Pulsá Aplicar para activarlo.");
                    }
                }
                if ui.button("×1").clicked(){
                    self.preferences.preset(1);
                    self.notice="Perfil normal seleccionado. Pulsá Aplicar o Desactivar todo para restaurar.".into();
                }
            });
            self.profiles.show(ui,&mut self.preferences);
            let compact=self.preferences.compact||ui.available_width()<750.0;
            let known=self.session.fresh(Instant::now());
            let values=self.report.active;
            let requested=self.report.requested;
            let cards=[("EXP","Experiencia",t::CYAN,values.exp,requested.exp),
                ("Gil","Dinero",t::GOLD,values.gil,requested.gil),
                ("PD / MRP","Maestría",t::GREEN,values.mrp,requested.mrp)];
            if compact{
                for (i,(label,subtitle,accent,current,wanted)) in cards.into_iter().enumerate(){
                    Self::reward_card(ui,lang,label,subtitle,accent,&mut self.preferences.selection[i],current,wanted,self.report.verified_writes[i],known,self.report.connected,true);
                }
            }else{
                ui.columns(3,|columns|{
                    for (i,(label,subtitle,accent,current,wanted)) in cards.into_iter().enumerate(){
                        Self::reward_card(&mut columns[i],lang,label,subtitle,accent,&mut self.preferences.selection[i],current,wanted,self.report.verified_writes[i],known,self.report.connected,false);
                    }
                });
            }
            if let Some(base)=self.report.rate{
                let selected=self.preferences.multipliers().mrp;
                if base*selected as f32>100.0{
                    ui.colored_label(t::AMBER,message(lang,&format!("Límite PD/MRP: coeficiente máximo 100 (aprox. {:.2}× efectivo).",scale_rate(base,selected)/base)));
                }
            }
            if !self.report.rate_supported&&self.report.connected{
                ui.colored_label(t::AMBER,tr(lang,"PD/MRP bloqueado si la firma o la fila de dificultad no se valida."));
            }
        }
        fn hotkey_panel(&mut self,ui:&mut egui::Ui,shared:&mut hotkey_state::HotkeyState){
            let lang=self.preferences.language;
            t::panel().show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let configured=self.preferences.hotkeys.enabled;
                let available=shared.registration.iter().filter(|r|matches!(r,Registration::Registered)).count();
                ui.horizontal_wrapped(|ui|{
                    ui.strong(tr(lang,"Atajos globales"));
                    if configured{t::status(ui,message(lang,&format!("{available}/6 disponibles")),if available==6{t::GREEN}else{t::AMBER});}
                    else{t::status(ui,tr(lang,"Desactivados"),t::MUTED);}
                    if !configured&&ui.add_enabled(self.hotkey_service.is_some(),t::primary(tr(lang,"Habilitar"))).clicked(){
                        self.preferences.hotkeys.enabled=true;
                        shared.update_registration(self.preferences.hotkeys);
                        self.hotkey_draft=self.preferences.hotkeys;
                        self.mark_changed();
                    }
                    if configured&&ui.button(tr(lang,"Deshabilitar")).clicked(){
                        self.preferences.hotkeys.enabled=false;
                        shared.update_registration(self.preferences.hotkeys);
                        self.hotkey_draft=self.preferences.hotkeys;
                        self.mark_changed();
                    }
                });
                if !self.hotkey_error.is_empty(){ui.colored_label(t::AMBER,message(lang,&self.hotkey_error));}
                egui::CollapsingHeader::new(tr(lang,"Configurar teclas")).id_salt("hotkey_config").default_open(!configured).show(ui,|ui|{
                    ui.checkbox(&mut self.hotkey_draft.enabled,tr(lang,"Habilitar atajos globales"));
                    t::muted(ui,tr(lang,"F6–F8 (por defecto) sólo cambian las casillas; Aplicar confirma los valores. F1–F11 admiten modificadores opcionales. Letras y números requieren Ctrl o Alt; evitá combinaciones de edición o de otras aplicaciones."));
                    for (i,label) in ACTION_LABELS.iter().enumerate(){
                        ui.push_id(("hotkey",i),|ui|{
                            ui.horizontal_wrapped(|ui|{
                                ui.strong(tr(lang,label));
                                t::muted(ui,self.preferences.hotkeys.bindings[i].label());
                            });
                            ui.horizontal_wrapped(|ui|{
                                let binding=&mut self.hotkey_draft.bindings[i];
                                egui::ComboBox::from_id_salt("key").selected_text(binding.key_label()).show_ui(ui,|ui|{
                                    for key in (1u8..=11).chain(b'A'..=b'Z').chain(b'0'..=b'9'){
                                        let label=super::hotkey_config::Binding{key,modifiers:0}.key_label();
                                        ui.selectable_value(&mut binding.key,key,label);
                                    }
                                });
                                egui::ComboBox::from_id_salt("mods").selected_text(tr(lang,MOD_NAMES[binding.modifiers as usize])).show_ui(ui,|ui|{
                                    for (value,name) in MOD_NAMES.iter().enumerate(){ui.selectable_value(&mut binding.modifiers,value as u8,tr(lang,name));}
                                });
                            });
                            if self.hotkey_draft!=self.preferences.hotkeys{
                                t::muted(ui,tr(lang,"Configuración nueva aún no guardada."));
                            }else{
                                match &shared.registration[i]{
                                    Registration::Disabled=>{t::muted(ui,tr(lang,"Desactivado"));}
                                    Registration::Pending=>{t::muted(ui,tr(lang,"Registrando…"));}
                                    Registration::Registered=>{t::status(ui,tr(lang,"Disponible"),t::GREEN);}
                                    Registration::Unavailable(err)=>{ui.colored_label(t::AMBER,message(lang,err));}
                                }
                            }
                        });
                        ui.separator();
                    }
                    let validation=self.hotkey_draft.validate();
                    if let Err(ref e)=validation{ui.colored_label(t::AMBER,message(lang,e));}
                    ui.horizontal_wrapped(|ui|{
                        let can_save=validation.is_ok()&&self.hotkey_service.is_some()&&self.hotkey_draft!=self.preferences.hotkeys;
                        if ui.add_enabled(can_save,t::primary(tr(lang,"Guardar configuración de teclas"))).clicked(){
                            self.preferences.hotkeys=self.hotkey_draft;
                            shared.update_registration(self.hotkey_draft);
                            self.notice="Configuración de atajos guardada. No modifica recompensas.".into();
                            self.mark_changed();
                        }
                        if ui.button(tr(lang,"Restablecer teclas")).clicked(){
                            let enabled=self.hotkey_draft.enabled;
                            self.hotkey_draft=HotkeyConfig{enabled,..HotkeyConfig::default()};
                        }
                        if ui.add_enabled(self.hotkey_draft!=self.preferences.hotkeys,egui::Button::new(tr(lang,"Cancelar cambios"))).clicked(){
                            self.hotkey_draft=self.preferences.hotkeys;
                        }
                        if ui.add_enabled(configured&&self.hotkey_service.is_some(),egui::Button::new(tr(lang,"Reintentar registro"))).clicked(){
                            shared.update_registration(self.preferences.hotkeys);
                        }
                    });
                });
            });
        }
        fn diagnostics_panel(&mut self,ui:&mut egui::Ui){
            let lang=self.preferences.language;
            t::panel().show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                ui.horizontal_wrapped(|ui|{
                    ui.strong(message(lang,&format!("Escrituras de la sesión: {}",self.report.writes)));
                    if self.report.connected{
                        t::muted(ui,message(lang,&format!("Enemigos: {}",self.report.enemies)));
                    }
                });
                if !self.report.message.is_empty(){ui.label(message(lang,&self.report.message));}
                if !self.notice.is_empty(){t::muted(ui,message(lang,&self.notice));}
                if !self.log_error.is_empty(){ui.colored_label(t::AMBER,message(lang,&self.log_error));}
                egui::CollapsingHeader::new(tr(lang,"Diagnóstico · solo lectura")).id_salt("diagnostics")
                    .default_open(!self.preferences.compact).show(ui,|ui|{
                        if self.report.connected{t::muted(ui,message(lang,&format!("Módulo 0x{:X}",self.report.base)));}
                        ui.label(message(lang,&format!("Clase de combate: {} · Relecturas: {}",if self.report.class_found{"resuelta"}else{"pendiente"},self.report.class_resets)));
                        let [exp,gil,mrp]=self.report.verified_writes;
                        ui.label(message(lang,&format!("Verificadas EXP / Gil / PD: {exp} / {gil} / {mrp}")));
                        t::muted(ui,tr(lang,"Incluye escrituras de restauración; no certifica el resultado de la batalla."));
                        if self.report.examples.is_empty(){t::muted(ui,tr(lang,"Entrá en combate para ver las recompensas base por enemigo."));}
                        for (i,(exp,gil)) in self.report.examples.iter().take(5).enumerate(){
                            t::muted(ui,message(lang,&format!("Enemigo {} · EXP {} · Gil {}",i+1,exp,gil)));
                        }
                        ui.label(message(lang,&match self.report.rate{
                            Some(v)=>format!("Coeficiente MRP original: {v:.3}"),
                            None=>"Coeficiente MRP: aún no validado".to_owned()
                        }));
                        ui.horizontal_wrapped(|ui|{
                            if ui.button(tr(lang,"Abrir registro")).clicked(){self.open_log();}
                            if ui.button(tr(lang,"Copiar resumen de diagnóstico")).clicked(){
                                let report=&self.report;
                                let selected=self.preferences.multipliers();
                                let fresh=self.session.fresh(Instant::now());
                                let [exp,gil,mrp]=report.verified_writes;
                                let summary=format!(
                                    "Resonance Trainer v{} | Steam build {}\nconnected={} fresh={} session={}\nselected={}/{}/{} requested={}/{}/{} active={}/{}/{}\nwrites={} verified={exp}/{gil}/{mrp} restoration_uncertain={}\n",
                                    env!("CARGO_PKG_VERSION"),profile::BUILD,report.connected,fresh,self.session.id,
                                    selected.exp,selected.gil,selected.mrp,report.requested.exp,report.requested.gil,report.requested.mrp,
                                    report.active.exp,report.active.gil,report.active.mrp,report.writes,report.restoration_uncertain
                                );
                                ui.ctx().copy_text(summary);
                                self.notice="Resumen de diagnóstico copiado.".into();
                            }
                        });
                    });
            });
        }
        fn actions(&mut self,ui:&mut egui::Ui)->bool{
            let lang=self.preferences.language;
            let fresh=self.session.fresh(Instant::now());
            ui.add_enabled(fresh,egui::Checkbox::new(&mut self.session.accepted,tr(lang,"Confirmo la copia del guardado para esta sesión.")));
            let can_apply=self.session.can_apply(self.busy,Instant::now());
            let selected=self.preferences.multipliers();
            t::muted(ui,message(lang,&format!("Para aplicar: EXP ×{} · Gil ×{} · PD ×{}",selected.exp,selected.gil,selected.mrp)));
            let mut apply_clicked=false;
            ui.horizontal_wrapped(|ui|{
                if ui.add_enabled(can_apply,t::primary(tr(lang,"Aplicar / actualizar"))).clicked(){
                    apply_clicked=true;
                }
                if ui.add_enabled(self.report.connected&&!self.session.disconnecting,t::danger(tr(lang,"Desactivar todo"))).clicked(){
                    self.notice="Cancelando solicitudes pendientes y restaurando valores.".into();
                    self.command(Command::Stop);
                }
                if ui.button(tr(lang,"Guardar ahora")).clicked(){self.save_preferences();}
            });
            if !self.report.connected{t::muted(ui,tr(lang,"Detectá el juego para habilitar Aplicar."));}
            else if !fresh{t::muted(ui,tr(lang,"Esperando un reporte vigente. No se aceptan nuevas aplicaciones."));}
            else if !self.session.accepted{t::muted(ui,tr(lang,"Confirmá la copia para habilitar Aplicar."));}
            else{t::muted(ui,tr(lang,"Aplicá antes de derrotar a los enemigos. Guardar ahora no activa nada."));}
            if self.report.restoration_uncertain{
                ui.colored_label(t::AMBER,tr(lang,"Restauración no confirmada. Cerrá el juego y revisá el guardado de prueba."));
            }
            t::muted(ui,message(lang,&self.save_status));
            t::muted(ui,tr(lang,"No cambies dificultad ni uses otros trainers. Desactivá y desconectá antes de salir."));
            apply_clicked
        }
        fn open_log(&mut self){
            match diagnostics::path(){
                Some(path) if path.is_file()=>{
                    let notepad=std::env::var_os("SystemRoot").map(std::path::PathBuf::from)
                        .map(|root|root.join("System32").join("notepad.exe"))
                        .filter(|exe|exe.is_absolute()&&exe.is_file());
                    let result=notepad.ok_or_else(||std::io::Error::new(std::io::ErrorKind::NotFound,"Windows Notepad not found"))
                        .and_then(|exe|std::process::Command::new(exe).arg(&path).spawn());
                    if let Err(e)=result{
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
            // Toda edición de preferencias comparte el mismo cerrojo con el
            // listener. No se pierde una selección realizada con la GUI oculta.
            let state=self.hotkey_state.clone();
            let mut shared=hotkey_state::lock(&state);
            let before=self.preferences;
            self.preferences=shared.preferences;
            self.poll_events();
            self.updates.poll();
            // Slow down idle UI refresh only; engine and input polling are unchanged.
            let responsive=self.report.connected||self.busy||self.polling||self.dirty||self.updates.is_pending();
            ctx.request_repaint_after(Duration::from_millis(if responsive{150}else{500}));
            // Acciones de seguridad fijas, independientes del desplazamiento del contenido.
            let apply_clicked=egui::TopBottomPanel::bottom("actions").resizable(false)
                .frame(egui::Frame::new().fill(t::PANEL).stroke(egui::Stroke::new(1.0_f32,t::BORDER))
                    .inner_margin(egui::Margin::same(12)))
                .show(ctx,|ui|self.actions(ui)).inner;
            egui::CentralPanel::default().show(ctx,|ui|{
                egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui|{
                    ui.horizontal_wrapped(|ui|{
                        ui.label(egui::RichText::new("RESONANCE").color(t::GOLD).size(24.0).strong());
                        ui.label(egui::RichText::new("Trainer").size(24.0));
                    });
                    t::muted(ui,format!("v{} · Steam · Build {} · Windows x64",env!("CARGO_PKG_VERSION"),profile::BUILD));
                    ui.horizontal_wrapped(|ui|{
                        ui.label(tr(self.preferences.language,"Idioma"));
                        egui::ComboBox::from_id_salt("language_selector")
                            .selected_text(self.preferences.language.native_name())
                            .show_ui(ui,|ui|{
                                ui.selectable_value(&mut self.preferences.language,Language::Spanish,Language::Spanish.native_name());
                                ui.selectable_value(&mut self.preferences.language,Language::English,Language::English.native_name());
                            });
                        let lang=self.preferences.language;
                        ui.checkbox(&mut self.preferences.compact,tr(lang,"Vista compacta"));
                        ui.checkbox(&mut self.preferences.always_on_top,tr(lang,"Siempre visible"))
                            .on_hover_text(tr(lang,"Mantiene la ventana sobre otras; no es un overlay del juego."));
                        if ui.button(tr(lang,"Acerca de")).clicked(){self.about_open=true;}
                    });
                    ui.add_space(3.0);
                    self.connection(ui);
                    ui.add_space(4.0);
                    self.rewards(ui);
                    ui.add_space(4.0);
                    self.diagnostics_panel(ui);
                    ui.add_space(4.0);
                    self.history.show(ui,self.preferences.language);
                    ui.add_space(4.0);
                    self.hotkey_panel(ui,&mut shared);
                });
            });
            branding::about(ctx,self.preferences.language,&mut self.about_open,&self.about_icon,&mut self.updates);
            // Captura la selección después de dibujar y procesar los controles.
            // Nunca reutiliza una solicitud de una sesión anterior.
            if apply_clicked&&self.session.can_apply(self.busy,Instant::now()){
                let m=self.preferences.multipliers();
                self.notice=format!("Enviando EXP ×{}, Gil ×{}, PD ×{} (sesión {}).",m.exp,m.gil,m.mrp,self.session.id);
                self.command(Command::Apply{session:self.session.id,multipliers:m,submitted_at:Instant::now(),hotkey:false});
            }
            if before!=self.preferences{
                if before.language!=self.preferences.language{ctx.request_repaint();}
                if before.auto_reconnect!=self.preferences.auto_reconnect{
                    self.command(Command::Reconnect(self.preferences.auto_reconnect));
                }
                if before.compact!=self.preferences.compact{
                    let size=if self.preferences.compact{COMPACT_SIZE}else{FULL_SIZE};
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(size[0],size[1])));
                }
                if before.always_on_top!=self.preferences.always_on_top{
                    use egui::viewport::WindowLevel;
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                        if self.preferences.always_on_top{WindowLevel::AlwaysOnTop}else{WindowLevel::Normal}));
                }
                self.mark_changed();
            }
            shared.preferences=self.preferences;
            if self.worker_failed{shared.session.invalidate();shared.busy=false;}
            else{shared.sync_consent(&self.session,Instant::now());}
            self.save_if_due();
        }
    }
    impl Drop for App{
        fn drop(&mut self){
            // Libera registros antes de apagar el worker. Incluso en modo
            // minimizado conserva las últimas preferencias de selección.
            // Revoke consent before joining the listener or queuing Exit.
            hotkey_state::lock(&self.hotkey_state).session.invalidate();
            drop(self.hotkey_service.take());
            {
                let mut shared=hotkey_state::lock(&self.hotkey_state);
                shared.session.invalidate();
                let should_save=self.dirty||self.preferences!=shared.preferences;
                self.preferences=shared.preferences;
                if should_save{let _=settings::save(self.preferences);}
            }
            let _=self.tx.send(Command::Exit);
            if let Some(handle)=self.worker.take(){let _=handle.join();}
        }
    }
    pub fn run()->eframe::Result<()>{
        // Hold the guard until the GUI and its worker have completely shut down.
        let _instance=match super::instance::acquire(){
            Ok(guard)=>guard,
            Err(error)=>{super::instance::show_error(&error);return Ok(());}
        };
        let (preferences,save_status)=match settings::load(){
            Ok(p)=>(p,"Preferencias cargadas; multiplicadores no activados.".to_owned()),
            Err(e)=>(Preferences::default(),e),
        };
        let size=if preferences.compact{COMPACT_SIZE}else{FULL_SIZE};
        let mut viewport=egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size([440.0,540.0]).with_icon(branding::window_icon());
        if preferences.always_on_top{viewport=viewport.with_always_on_top();}
        let options=eframe::NativeOptions{viewport,..Default::default()};
        eframe::run_native(branding::APP_NAME,options,Box::new(move|cc|Ok(Box::new(App::new(cc,preferences,save_status)))))

    }
}

#[cfg(all(windows,target_pointer_width="64"))]
fn main()->eframe::Result<()>{gui::run()}
#[cfg(not(all(windows,target_pointer_width="64")))]
fn main(){eprintln!("Resonance Trainer requiere Windows de 64 bits.");}
