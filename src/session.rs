// Worker de Windows: sólo este hilo posee el motor y sus punteros.
use crate::{diagnostics,engine::{Engine,Report},reconnect::{Watch,Decision,MAX_ATTEMPTS},rewards::Multipliers,windows::Process,hotkey_state::{self,Shared}};
use crate::history::{EndReason, History, SessionStart};
use std::{sync::mpsc::{Sender,Receiver,RecvTimeoutError},time::{Duration,Instant}};

pub enum Command{
    Connect, Apply{session:u64,multipliers:Multipliers,submitted_at:Instant,hotkey:bool}, Stop, Disconnect,
    HotkeyNotice(String),
    Reconnect(bool), Exit,
}
pub enum Event{
    State{session:u64,report:Report}, Disconnected{session:u64,report:Report}, Search{polling:bool,busy:bool},
    Notice(String), LogError(String), History { history:History, error:String },
}
const PROBE_INTERVAL:Duration=Duration::from_secs(3);
const SCAN_INTERVAL:Duration=Duration::from_millis(400);
const REPORT_INTERVAL:Duration=Duration::from_millis(400);

struct Logger{failure_reported:bool,last_warning:Option<String>,last_snapshot:Option<String>}
impl Logger{
    fn new()->Self{Self{failure_reported:false,last_warning:None,last_snapshot:None}}
    fn record(&mut self,tx:&Sender<Event>,message:&str){
        match diagnostics::append(message){
            Ok(())=>{
                if self.failure_reported{
                    self.failure_reported=false;
                    let _=tx.send(Event::LogError(String::new()));
                }
            }
            Err(err)=>{
                if !self.failure_reported{
                    self.failure_reported=true;
                    let _=tx.send(Event::LogError(err));
                }
            }
        }
    }
    fn warning(&mut self,tx:&Sender<Event>,message:&str){
        if self.last_warning.as_deref()!=Some(message){
            self.last_warning=Some(message.to_owned());
            self.record(tx,&format!("WARN {message}"));
        }
    }
    fn snapshot(&mut self,tx:&Sender<Event>,session:u64,report:&Report){
        let a=report.active;
        let r=report.requested;
        let [exp,gil,mrp]=report.verified_writes;
        let text=format!("Sesión {session} PID {} conectado={} enemigos={} clase_relecturas={} solicitados={}/{}/{} armados={}/{}/{} escrituras={} verificadas(EXP/Gil/PD)={exp}/{gil}/{mrp}",report.pid,report.connected,report.enemies,report.class_resets,r.exp,r.gil,r.mrp,a.exp,a.gil,a.mrp,report.writes);
        if self.last_snapshot.as_deref()!=Some(text.as_str()){
            self.record(tx,&format!("INFO {text}"));
            self.last_snapshot=Some(text);
        }
    }
    fn check_report(&mut self,tx:&Sender<Event>,report:&Report){
        let normal=report.message.starts_with("Build verificada")
            ||report.message.starts_with("Lectura validada")
            ||report.message.starts_with("Esperando la clase")
            ||report.message.starts_with("Solicitud en espera")
            ||report.message.starts_with("Multiplicadores armados");
        if report.restoration_uncertain||!normal{self.warning(tx,&report.message);}
    }
}
// Observational session history. It never participates in authorization or
// the reward engine and only stores final counters after e.stop().
struct HistoryRecorder {
    history: Option<History>,
    active: Option<SessionStart>,
}
impl HistoryRecorder {
    fn new(tx:&Sender<Event>)->Self{
        match History::load(){
            Ok(history)=>{
                let _=tx.send(Event::History{history:history.clone(),error:String::new()});
                Self{history:Some(history),active:None}
            }
            Err(error)=>{
                let _=diagnostics::append(&format!("WARN {error}"));
                let _=tx.send(Event::History{history:History::default(),error});
                Self{history:None,active:None}
            }
        }
    }
    fn start(&mut self){self.active=Some(SessionStart::now());}
    fn finish(&mut self,tx:&Sender<Event>,report:&Report,reason:EndReason){
        let Some(start)=self.active.take() else{return;};
        let Some(history)=self.history.as_mut() else{return;};
        history.add(start.finish(reason,report.writes,report.verified_writes,report.restoration_uncertain));
        // On a write failure the view keeps the in-memory records and warns.
        // A later successful save in this run can persist them.
        let error=history.save().err().unwrap_or_default();
        if !error.is_empty(){let _=diagnostics::append(&format!("WARN {error}"));}
        let _=tx.send(Event::History{history:history.clone(),error});
    }
}
fn send_state(tx:&Sender<Event>,shared:&Shared,session:u64,report:Report){
    let mut state=hotkey_state::lock(shared);
    state.session.receive(session,report.connected,Instant::now());
    let _=tx.send(Event::State{session,report});
}
fn search_state(tx:&Sender<Event>,shared:&Shared,watch:&Watch,busy:bool){
    let mut state=hotkey_state::lock(shared);
    state.busy=busy;
    let _=tx.send(Event::Search{polling:watch.polling(),busy});
}
fn detached(message:String)->Report{
    Report{message,..Default::default()}
}
fn reset_report(mut report:Report,message:String)->Report{
    report.connected=false;
    report.active=Multipliers::default();
    report.requested=Multipliers::default();
    report.enemies=0;
    report.examples.clear();
    report.exp_ready=false;report.gil_ready=false;
    report.rate=None;report.rate_supported=false;report.class_found=false;
    report.message=message;
    report
}
fn connect_attempt(tx:&Sender<Event>,logger:&mut Logger,pid:u32)->Result<Engine,String>{
    logger.record(tx,&format!("INFO Detectando PID {pid}"));
    let mut engine=Engine::connect()?;
    if engine.report().pid!=pid{
        return Err("El proceso cambió durante la conexión. Se exige una nueva detección.".into());
    }
    engine.tick(true)?;
    let report=engine.report();
    if report.active!=Multipliers::default()||report.requested!=Multipliers::default()||report.writes!=0{
        engine.stop();
        return Err("Estado inicial inesperado: conexión rechazada. Reiniciá el juego.".into());
    }
    Ok(engine)
}
pub fn worker(rx:Receiver<Command>,tx:Sender<Event>,auto_reconnect:bool,shared:Shared){
    let mut engine:Option<Engine>=None;
    let mut watch=Watch::new(auto_reconnect);
    let mut session=0u64;
    let mut force_probe=false;
    let mut last_probe=Instant::now();
    let mut last_scan=Instant::now();
    let mut last_report=Instant::now();
    let mut logger=Logger::new();
    let mut history=HistoryRecorder::new(&tx);
    logger.record(&tx,&format!("INFO Resonance Trainer v{} iniciado; las escrituras comienzan desactivadas",env!("CARGO_PKG_VERSION")));
    search_state(&tx,&shared,&watch,false);
    loop {
        match rx.recv_timeout(Duration::from_millis(100)){
            Ok(Command::Exit)|Err(RecvTimeoutError::Disconnected)=>break,
            Ok(Command::Connect)=>{
                if engine.is_none(){
                    watch.manual_start();force_probe=true;
                    search_state(&tx,&shared,&watch,true);
                }
            }
            Ok(Command::Reconnect(enabled))=>{
                watch.enabled=enabled;
                search_state(&tx,&shared,&watch,false);
                logger.record(&tx,&format!("INFO Reconexión automática: {enabled}"));
            }
            Ok(Command::HotkeyNotice(message))=>{
                logger.record(&tx,&format!("INFO Atajo: {message}"));
                let _=tx.send(Event::Notice(message));
            }
            Ok(Command::Apply{session:requested_session,multipliers:m,submitted_at,hotkey})=>{
                logger.record(&tx,&format!("INFO Aplicar recibido: sesión {requested_session}; sesión actual {session}; origen {}; EXP {}x Gil {}x PD {}x",if hotkey{"atajo"}else{"interfaz"},m.exp,m.gil,m.mrp));
                // Recheck both sources at consumption, not just when queued.
                let allowed=hotkey_state::lock(&shared)
                    .authorize_queued_apply(requested_session,submitted_at,Instant::now(),hotkey);
                if !allowed{
                    logger.warning(&tx,"Solicitud vencida o sin autorización de la sesión actual.");
                    let _=tx.send(Event::Notice("Solicitud descartada: venció o cambió la autorización. Volvé a pulsar Aplicar.".into()));
                }else if requested_session!=session || !engine.as_ref().is_some_and(|e|e.alive()){
                    logger.warning(&tx,"Solicitud de aplicación descartada: sesión antigua o juego no disponible.");
                    let _=tx.send(Event::Notice("Solicitud descartada: cambió o se cerró la sesión del juego.".into()));
                } else if let Some(e)=engine.as_mut(){
                    match e.set(m){
                        Ok(())=>{
                            logger.record(&tx,&format!("INFO Sesión {session}: EXP {}x; Gil {}x; MRP {}x solicitados",m.exp,m.gil,m.mrp));
                            let r=e.report();
                            logger.check_report(&tx,&r);
                            logger.snapshot(&tx,session,&r);
                            send_state(&tx,&shared,session,r);
                            let _=tx.send(Event::Notice("Solicitud aceptada; las fuentes pendientes se validan por separado.".into()));
                        }
                        Err(err)=>{
                            logger.warning(&tx,&err);
                            let _=tx.send(Event::Notice(err));
                        }
                    }
                }
            }
            Ok(Command::Stop)=>{
                if let Some(e)=engine.as_mut(){
                    e.stop();
                    let r=e.report();
                    logger.check_report(&tx,&r);
                    logger.snapshot(&tx,session,&r);
                    logger.record(&tx,if r.restoration_uncertain{"WARN Desactivación solicitada; restauración no confirmada"}else{"INFO Desactivación solicitada"});
                    send_state(&tx,&shared,session,r);
                    let _=tx.send(Event::Notice("Solicitudes pendientes canceladas.".into()));
                }
            }
            Ok(Command::Disconnect)=>{
                watch.cancel();force_probe=false;
                let mut report=Report::default();
                if let Some(mut e)=engine.take(){
                    e.stop();report=e.report();
                    if report.restoration_uncertain&&e.alive(){watch.quarantine(report.pid);}
                    logger.check_report(&tx,&report);
                }
                let message=if report.restoration_uncertain{
                    "Desconectado; restauración no confirmada. Reiniciá el juego antes de una nueva prueba."
                }else{"Desconectado por el usuario; búsqueda cancelada."};
                logger.record(&tx,&format!("INFO {message}"));
                let report=reset_report(report,message.into());
                let history_report=report.clone();
                logger.snapshot(&tx,session,&report);
                {
                    let mut state=hotkey_state::lock(&shared);
                    state.session.complete_disconnect(session,Instant::now());
                    let _=tx.send(Event::Disconnected{session,report});
                }
                search_state(&tx,&shared,&watch,false);
                history.finish(&tx,&history_report,EndReason::Disconnect);
            }
            Err(RecvTimeoutError::Timeout)=>{}
        }

        if let Some(e)=engine.as_mut(){
            let scan=last_scan.elapsed()>=SCAN_INTERVAL;
            if scan{last_scan=Instant::now();}
            match e.tick(scan){
                Err(err)=>{
                    // Si hubo un error con el proceso aún vivo, jamás se
                    // reacumula la recompensa tomando valores no restaurados.
                    e.stop();
                    let report=e.report();
                    let alive=e.alive();
                    if alive{watch.quarantine(report.pid);}
                    logger.check_report(&tx,&report);
                    logger.warning(&tx,&err);
                    let message=if alive{
                        format!("{err} — sesión bloqueada hasta reiniciar el juego.")
                    }else if watch.polling(){
                        "Juego cerrado. Esperando el nuevo proceso; multiplicadores desactivados.".into()
                    }else{"Juego cerrado; multiplicadores desactivados.".into()};
                    let report=reset_report(report,message);
                    let history_report=report.clone();
                    logger.snapshot(&tx,session,&report);
                    send_state(&tx,&shared,session,report);
                    engine=None;
                    last_probe=Instant::now();
                    search_state(&tx,&shared,&watch,false);
                    history.finish(&tx,&history_report,if alive{EndReason::Error}else{EndReason::GameClosed});
                }
                Ok(())=>{
                    if last_report.elapsed()>=REPORT_INTERVAL{
                        let report=e.report();
                        logger.check_report(&tx,&report);
                        logger.snapshot(&tx,session,&report);
                        send_state(&tx,&shared,session,report);
                        last_report=Instant::now();
                    }
                }
            }
        }

        // La reconexión es una lectura/validación nueva, no la reutilización de
        // una instancia de Engine. Nunca se guarda ni se reenvía Command::Apply.
        if engine.is_none()&&(force_probe||(watch.polling()&&last_probe.elapsed()>=PROBE_INTERVAL)){
            force_probe=false;last_probe=Instant::now();
            match Process::probe_pid(){
                Err(err)=>{
                    logger.warning(&tx,&err);
                    send_state(&tx,&shared,session,detached(err));
                }
                Ok(pid)=>{
                    watch.observe(pid);
                    match watch.decision(){
                        Decision::Wait=>{
                            send_state(&tx,&shared,session,detached(if watch.polling(){"Esperando que abras el juego…".into()}else{"Abrí el juego y elegí Detectar.".into()}));
                        }
                        Decision::Quarantined=>{
                            send_state(&tx,&shared,session,detached("Este proceso quedó bloqueado tras un error. Cerrá y reiniciá el juego.".into()));
                        }
                        Decision::Exhausted=>{
                            send_state(&tx,&shared,session,detached(format!("Se agotaron {MAX_ATTEMPTS} intentos para este proceso. Revisá el registro o pulsá Detectar para reintentar.")));
                        }
                        Decision::Attempt=>{
                            let pid=pid.expect("Decision::Attempt exige un PID");
                            watch.attempted();
                            search_state(&tx,&shared,&watch,true);
                            let _=tx.send(Event::Notice("Validando SHA-256, módulo y firmas del juego…".into()));
                            match connect_attempt(&tx,&mut logger,pid){
                                Ok(e)=>{
                                    session=session.wrapping_add(1);
                                    watch.connected();
                                    logger.last_warning=None;
                                    logger.record(&tx,&format!("INFO Sesión {session}: PID {pid} validado; multiplicadores desactivados"));
                                    let report=e.report();
                                    logger.snapshot(&tx,session,&report);
                                    send_state(&tx,&shared,session,report);
                                    let _=tx.send(Event::Notice("Conectado. Confirmá el guardado de prueba para activar multiplicadores.".into()));
                                    history.start();
                                    engine=Some(e);
                                    last_scan=Instant::now();last_report=Instant::now();
                                }
                                Err(err)=>{
                                    logger.warning(&tx,&err);
                                    send_state(&tx,&shared,session,detached(err));
                                }
                            }
                            // El intervalo se cuenta al finalizar el intento.
                            last_probe=Instant::now();
                        }
                    }
                }
            }
            search_state(&tx,&shared,&watch,false);
        }
    }
    if let Some(mut e)=engine.take(){
        e.stop();let r=e.report();
        history.finish(&tx,&r,EndReason::TrainerClosed);
        logger.check_report(&tx,&r);
    }
    hotkey_state::lock(&shared).session.invalidate();
    logger.record(&tx,"INFO Trainer cerrado");
}
