// Control asíncrono de la ventana propia (nunca la del juego).
// ShowWindowAsync sólo confirma que inició la petición, no el estado final.
// Se comprueba IsIconic/IsWindowVisible y se solicita el primer plano por separado.
// El listener puede seguir atendiendo F6–F10 durante la transición.
use std::{mem::{size_of,zeroed},time::{Duration,Instant}};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GetForegroundWindow,GetWindow,GetWindowLongPtrW,GetWindowPlacement,GetWindowThreadProcessId,
        IsIconic,IsWindow,IsWindowVisible,PostMessageW,SetForegroundWindow,SetWindowPlacement,GW_HWNDPREV,
        SetWindowPos,ShowWindowAsync,GWL_EXSTYLE,HWND_TOP,HWND_TOPMOST,SC_RESTORE,
        SW_MINIMIZE,SW_RESTORE,SW_SHOWNOACTIVATE,SWP_ASYNCWINDOWPOS,SWP_NOACTIVATE,
        SWP_NOMOVE,SWP_NOSIZE,SWP_SHOWWINDOW,WM_SYSCOMMAND,WINDOWPLACEMENT,
        WPF_ASYNCWINDOWPLACEMENT,WS_EX_TOPMOST,
    },
};

const FIRST_FALLBACK:Duration=Duration::from_millis(200);
const SECOND_FALLBACK:Duration=Duration::from_millis(500);
const FOCUS_WAIT:Duration=Duration::from_millis(250);
const TIMEOUT:Duration=Duration::from_millis(1800);

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Observed{
    iconic:bool,
    visible:bool,
    foreground:bool,
}
impl Observed{
    fn restored(self)->bool{!self.iconic&&self.visible}
    fn wants_restore(self,retry:bool)->bool{!self.restored()||(retry&&!self.foreground)}
}

#[derive(Debug)]
enum Phase{
    Minimizing{started:Instant},
    Restoring{
        started:Instant,
        system_fallback:bool,
        placement_fallback:bool,
        raised:Option<(Instant,bool,bool)>,
    },
}
pub struct WindowToggle{
    handle:Option<isize>,
    phase:Option<Phase>,
    key:String,
    retry_foreground:bool,
}
impl WindowToggle{
    pub fn new(handle:Option<isize>)->Self{
        Self{handle,phase:None,key:"F11".into(),retry_foreground:false}
    }
    fn hwnd(&self)->Result<HWND,String>{
        let hwnd=self.handle.ok_or("Ventana nativa no disponible.")? as HWND;
        let mut pid=0u32;
        if unsafe{IsWindow(hwnd)}==0||unsafe{GetWindowThreadProcessId(hwnd,&mut pid)}==0||pid!=std::process::id(){
            Err("La ventana del trainer ya no es válida.".into())
        }else{Ok(hwnd)}
    }
    fn observe(hwnd:HWND)->Observed{
        unsafe{
            Observed{iconic:IsIconic(hwnd)!=0,visible:IsWindowVisible(hwnd)!=0,foreground:GetForegroundWindow()==hwnd}
        }
    }
    pub fn toggle(&mut self,key:&str)->String{
        let hwnd=match self.hwnd(){Ok(h)=>h,Err(e)=>return format!("{key}: {e}")};
        if self.phase.is_some(){return format!("{key}: esperando la transición de ventana en curso.");}
        self.key=key.into();
        let observed=Self::observe(hwnd);
        let started=Instant::now();
        if observed.wants_restore(self.retry_foreground){
            // Si ya está desminimizada, no la vuelvas a minimizar al reintentar
            // una restauración que Windows dejó en segundo plano.
            if !observed.restored(){
                unsafe{ShowWindowAsync(hwnd,SW_RESTORE);}
            }
            self.phase=Some(Phase::Restoring{
                started,system_fallback:false,placement_fallback:false,raised:None,
            });
            format!("{key}: restauración en curso (minimizada={}, visible={}).",observed.iconic,observed.visible)
        }else{
            self.retry_foreground=false;
            unsafe{ShowWindowAsync(hwnd,SW_MINIMIZE);}
            self.phase=Some(Phase::Minimizing{started});
            format!("{key}: minimizar ventana en curso.")
        }
    }
    fn restore_without_activation(hwnd:HWND){
        // Conserva el rectángulo y la colocación normal de Windows. Este
        // respaldo no depende del permiso para activar una ventana.
        let mut placement:WINDOWPLACEMENT=unsafe{zeroed()};
        placement.length=size_of::<WINDOWPLACEMENT>() as u32;
        let queued=unsafe{
            if GetWindowPlacement(hwnd,&mut placement)!=0{
                placement.flags|=WPF_ASYNCWINDOWPLACEMENT;
                placement.showCmd=SW_SHOWNOACTIVATE as u32;
                SetWindowPlacement(hwnd,&placement)!=0
            }else{false}
        };
        if !queued{unsafe{ShowWindowAsync(hwnd,SW_SHOWNOACTIVATE);}}
    }
    fn raise(hwnd:HWND)->(bool,bool){
        // Conserva la preferencia Siempre visible: no cambia una ventana
        // normal a topmost ni degrada una que ya era topmost.
        let topmost=unsafe{GetWindowLongPtrW(hwnd,GWL_EXSTYLE)}&(WS_EX_TOPMOST as isize)!=0;
        let insert_after=if topmost{HWND_TOPMOST}else{HWND_TOP};
        let raised=unsafe{
            SetWindowPos(hwnd,insert_after,0,0,0,0,
                SWP_NOMOVE|SWP_NOSIZE|SWP_SHOWWINDOW|SWP_NOACTIVATE|SWP_ASYNCWINDOWPOS)!=0
        };
        // Windows puede rechazar la activación (p. ej. el foco pertenece a
        // otra aplicación). No simulamos pulsaciones ni alteramos su política.
        let focused=unsafe{SetForegroundWindow(hwnd)!=0};
        (raised,focused)
    }
    // ¿La ventana propia quedó por encima de la ventana activa? No se lee
    // el contenido ni el título de las demás ventanas; sólo se compara el
    // orden que Windows informa. Un recorrido acotado evita ciclos.
    fn above_foreground(hwnd:HWND)->bool{
        let foreground=unsafe{GetForegroundWindow()};
        if foreground==hwnd{return true;}
        if foreground.is_null(){return false;}
        let mut above=unsafe{GetWindow(foreground,GW_HWNDPREV)};
        for _ in 0..128{
            if above.is_null(){return false;}
            if above==hwnd{return true;}
            above=unsafe{GetWindow(above,GW_HWNDPREV)};
        }
        false
    }
    pub fn poll(&mut self)->Option<String>{
        let phase=self.phase.take()?;
        let hwnd=match self.hwnd(){
            Ok(h)=>h,Err(e)=>return Some(format!("{}: {e}",self.key)),
        };
        let now=Instant::now();
        let observed=Self::observe(hwnd);
        match phase{
            Phase::Minimizing{started}=>{
                if observed.iconic{
                    self.retry_foreground=false;
                    return Some(format!("{}: minimización confirmada.",self.key));
                }
                if now.saturating_duration_since(started)>=TIMEOUT{
                    return Some(format!("{}: Windows no confirmó la minimización (visible={}, minimizada={}).",self.key,observed.visible,observed.iconic));
                }
                self.phase=Some(Phase::Minimizing{started});
            }
            Phase::Restoring{started,mut system_fallback,mut placement_fallback,mut raised}=>{
                let age=now.saturating_duration_since(started);
                if observed.restored(){
                    if observed.foreground{
                        self.retry_foreground=false;
                        return Some(format!("{}: restaurada y en primer plano.",self.key));
                    }
                    if raised.is_none(){
                        let (z_order,focus)=Self::raise(hwnd);
                        raised=Some((now,z_order,focus));
                    }
                    if let Some((at,z_order,focus))=raised{
                        if now.saturating_duration_since(at)>=FOCUS_WAIT{
                            let above=Self::above_foreground(hwnd);
                            self.retry_foreground=!above;
                            if above{
                                return Some(format!("{}: restaurada sobre la ventana activa, sin cambiar el foco.",self.key));
                            }
                            return Some(format!("{}: desminimizada según Windows, pero primer plano no confirmado (orden solicitado={z_order}, foco solicitado={focus}). Pulsá el atajo otra vez para traerla delante.",self.key));
                        }
                    }
                }else{
                    // El comando de sistema se procesa en el hilo de la GUI.
                    if age>=FIRST_FALLBACK&&!system_fallback{
                        unsafe{PostMessageW(hwnd,WM_SYSCOMMAND,SC_RESTORE as usize,0);}
                        system_fallback=true;
                    }
                    // Si el intento con activación no logró restaurar, fuerza
                    // únicamente el estado mostrado sin exigir el foco.
                    if age>=SECOND_FALLBACK&&!placement_fallback{
                        Self::restore_without_activation(hwnd);
                        placement_fallback=true;
                    }
                }
                if age>=TIMEOUT{
                    self.retry_foreground=true;
                    return Some(format!("{}: restauración no confirmada (minimizada={}, visible={}, primer plano={}).",self.key,observed.iconic,observed.visible,observed.foreground));
                }
                self.phase=Some(Phase::Restoring{started,system_fallback,placement_fallback,raised});
            }
        }
        None
    }
}

#[cfg(test)]
mod tests{
    use super::Observed;
    #[test] fn minimized_or_hidden_requires_restore(){
        assert!(Observed{iconic:true,visible:true,foreground:false}.wants_restore(false));
        assert!(Observed{iconic:false,visible:false,foreground:false}.wants_restore(false));
    }
    #[test] fn failed_foreground_retries_without_minimizing(){
        let background=Observed{iconic:false,visible:true,foreground:false};
        assert!(!background.wants_restore(false));
        assert!(background.wants_restore(true));
        assert!(!Observed{foreground:true,..background}.wants_restore(true));
    }
}
