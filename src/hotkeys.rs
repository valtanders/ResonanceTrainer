// Atajos globales registrados por Windows. No usa hooks, no lee el teclado
// completo ni abre el proceso del juego. El worker conserva toda escritura.
use crate::{
    hotkey_config::{HotkeyConfig,ACTION_LABELS},
    hotkey_state::{self,Registration,Shared},
    session::Command,
    settings,window_toggle::WindowToggle,
};
use eframe::egui;
use std::{mem::zeroed,ptr::null_mut,sync::{
    atomic::{AtomicBool,Ordering},mpsc::Sender,Arc,
},thread,time::{Duration,Instant}};
use windows_sys::Win32::{
    System::SystemInformation::GetTickCount,
    UI::{
        Input::KeyboardAndMouse::{RegisterHotKey,UnregisterHotKey,MOD_NOREPEAT},
        WindowsAndMessaging::{PeekMessageW,PM_REMOVE,MSG,WM_HOTKEY},
    },
};

pub struct Service{
    stop:Arc<AtomicBool>,
    thread:Option<thread::JoinHandle<()>>,
}
impl Service{
    pub fn start(shared:Shared,tx:Sender<Command>,ctx:egui::Context,hwnd:Option<isize>)->Result<Self,String>{
        let stop=Arc::new(AtomicBool::new(false));
        let signal=stop.clone();
        let thread=thread::Builder::new().name("resonance-hotkeys".into())
            .spawn(move||run(shared,tx,ctx,hwnd,signal))
            .map_err(|e|format!("No se pudo iniciar el servicio de atajos: {e}"))?;
        Ok(Self{stop,thread:Some(thread)})
    }
}
impl Drop for Service{
    fn drop(&mut self){
        self.stop.store(true,Ordering::Release);
        if let Some(thread)=self.thread.take(){let _=thread.join();}
    }
}

struct Registered{keys:[bool;6]}
impl Registered{
    fn new()->Self{Self{keys:[false;6]}}
    fn clear(&mut self){
        for (i,registered) in self.keys.iter_mut().enumerate(){
            if *registered{unsafe{UnregisterHotKey(null_mut(),i as i32+1);}}
            *registered=false;
        }
    }
    fn register(&mut self,config:HotkeyConfig,hwnd:Option<isize>)->[Registration;6]{
        self.clear();
        // Descarta WM_HOTKEY pendientes de la configuración anterior.
        while next_message().is_some(){}
        if !config.enabled{return std::array::from_fn(|_|Registration::Disabled);}
        if let Err(e)=config.validate(){return std::array::from_fn(|_|Registration::Unavailable(e.clone()));}
        std::array::from_fn(|i|{
            if i==5&&hwnd.is_none(){return Registration::Unavailable("Ventana nativa no disponible".into());}
            let b=config.bindings[i];
            let ok=unsafe{RegisterHotKey(null_mut(),i as i32+1,u32::from(b.modifiers)|MOD_NOREPEAT,b.vk())};
            if ok!=0{
                self.keys[i]=true;Registration::Registered
            }else{
                Registration::Unavailable(format!("Windows rechazó {}: {}",b.label(),std::io::Error::last_os_error()))
            }
        })
    }
}
impl Drop for Registered{fn drop(&mut self){self.clear();}}

fn next_message()->Option<MSG>{
    let mut msg:MSG=unsafe{zeroed()};
    (unsafe{PeekMessageW(&mut msg,null_mut(),WM_HOTKEY,WM_HOTKEY,PM_REMOVE)}!=0).then_some(msg)
}
fn notify(tx:&Sender<Command>,ctx:&egui::Context,message:String){
    let _=tx.send(Command::HotkeyNotice(message));
    ctx.request_repaint();
}

fn run(shared:Shared,tx:Sender<Command>,ctx:egui::Context,hwnd:Option<isize>,stop:Arc<AtomicBool>){
    let mut registered=Registered::new();
    let mut current:Option<(HotkeyConfig,u64)>=None;
    let mut window=WindowToggle::new(hwnd);
    // PeekMessage crea la cola de mensajes del hilo que registra las teclas.
    let _=next_message();
    while !stop.load(Ordering::Acquire){
        if let Some(message)=window.poll(){
            notify(&tx,&ctx,message);
        }
        let (config,revision)={
            let state=hotkey_state::lock(&shared);
            (state.preferences.hotkeys,state.revision)
        };
        if current!=Some((config,revision)){
            let status=registered.register(config,hwnd);
            let mut state=hotkey_state::lock(&shared);
            if state.preferences.hotkeys==config&&state.revision==revision{
                state.registration=status;
                let unavailable=state.registration.iter().filter(|v|matches!(v,Registration::Unavailable(_))).count();
                drop(state);
                notify(&tx,&ctx,if config.enabled{
                    format!("Atajos globales configurados; {unavailable} no disponibles.")
                }else{"Atajos globales desactivados.".into()});
            }
            current=Some((config,revision));
        }
        for _ in 0..24{
            if stop.load(Ordering::Acquire){break;}
            let Some(msg)=next_message() else{break;};
            let Some(index)=msg.wParam.checked_sub(1).filter(|i|*i<6) else{continue;};
            if !registered.keys[index]{continue;}
            let mut state=hotkey_state::lock(&shared);
            if !state.preferences.hotkeys.enabled||current!=Some((state.preferences.hotkeys,state.revision)){continue;}
            let binding=state.preferences.hotkeys.bindings[index];
            // Windows incluye la tecla y sus modificadores en lParam.
            let bits=msg.lParam as u32;
            if (bits>>16)!=binding.vk()||(bits&7)!=u32::from(binding.modifiers){continue;}
            let key=binding.label();
            match index{
                0..=2=>{
                    let enabled=state.toggle_selection(index).unwrap_or(false);
                    // Guardado serializado con la GUI. Funciona aun minimizado.
                    let saved=settings::save(state.preferences);
                    drop(state);
                    let message=format!("{key}: {} {} (sólo selección; pulsá Aplicar para escribir).",
                        ACTION_LABELS[index],if enabled{"marcado"}else{"desmarcado"});
                    notify(&tx,&ctx,match saved{Ok(())=>message,Err(e)=>format!("{message} {e}")});
                }
                3=>{
                    let now=Instant::now();
                    // La hora de MSG es la del evento de Windows, incluso si
                    // el listener estuvo esperando el cerrojo de la interfaz.
                    let age=Duration::from_millis(u64::from(unsafe{GetTickCount()}.wrapping_sub(msg.time)));
                    let request=state.apply_selection(now);
                    drop(state);
                    if age>Duration::from_secs(2){
                        notify(&tx,&ctx,format!("{key}: solicitud vencida; volvé a pulsar la tecla."));
                    }else if let Some((session,multipliers))=request{
                        let pressed=now.checked_sub(age).unwrap_or(now);
                        let _=tx.send(Command::Apply{session,multipliers,submitted_at:pressed,hotkey:true});
                        ctx.request_repaint();
                    }else{
                        notify(&tx,&ctx,format!("{key}: Aplicar bloqueado. Detectá el juego y confirmá la copia en esta sesión."));
                    }
                }
                4=>{
                    drop(state);
                    // Parar siempre es seguro: nunca requiere consentimiento.
                    let _=tx.send(Command::Stop);
                    ctx.request_repaint();
                }
                5=>{
                    drop(state);
                    let message=window.toggle(&key);
                    notify(&tx,&ctx,message);
                }
                _=>{}
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
    registered.clear();
}
