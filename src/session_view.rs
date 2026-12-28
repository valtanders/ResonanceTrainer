// Estado de seguridad de la interfaz, comprobable sin acceso al juego.
use std::time::{Duration,Instant};
const MAX_REPORT_AGE:Duration=Duration::from_secs(8);

#[derive(Default,Debug)]
pub struct SessionView{
    pub id:u64,
    pub accepted:bool,
    pub disconnecting:bool,
    connected:bool,
    last_report:Option<Instant>,
}
impl SessionView{
    // Ignora reportes de sesiones antiguas y no muestra estados activos mientras
    // se espera la confirmación de una desconexión manual.
    pub fn receive(&mut self,id:u64,connected:bool,now:Instant)->bool{
        if id<self.id || self.disconnecting{return false;}
        if id!=self.id || !connected || !self.fresh(now){self.accepted=false;}
        self.id=id;
        self.connected=connected;
        self.last_report=Some(now);
        true
    }
    // Sólo el reconocimiento explícito del comando habilita una conexión nueva.
    pub fn complete_disconnect(&mut self,id:u64,now:Instant)->bool{
        if id<self.id{return false;}
        self.disconnecting=false;
        self.receive(id,false,now)
    }
    pub fn begin_disconnect(&mut self){
        self.disconnecting=true;
        self.accepted=false;
    }
    pub fn invalidate(&mut self){
        self.accepted=false;
        self.last_report=None;
        self.connected=false;
        self.disconnecting=false;
    }
    pub fn fresh(&self,now:Instant)->bool{
        self.connected&&!self.disconnecting&&self.last_report.is_some_and(|last|
            now.saturating_duration_since(last)<=MAX_REPORT_AGE)
    }
    pub fn can_apply(&self,busy:bool,now:Instant)->bool{
        self.accepted&&!busy&&self.fresh(now)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn new_session_requires_new_consent(){
        let now=Instant::now();
        let mut v=SessionView::default();
        assert!(v.receive(1,true,now));
        v.accepted=true;
        assert!(v.can_apply(false,now));
        assert!(v.receive(2,true,now));
        assert!(!v.accepted);
        assert!(!v.can_apply(false,now));
        assert!(!v.receive(1,true,now));
        assert_eq!(v.id,2);
    }
    #[test] fn disconnect_ignores_queued_connected_states(){
        let now=Instant::now();
        let mut v=SessionView::default();
        v.receive(1,true,now);
        v.accepted=true;
        v.begin_disconnect();
        assert!(!v.fresh(now));
        assert!(!v.receive(1,true,now));
        assert!(!v.can_apply(false,now));
        assert!(!v.receive(1,false,now));
        assert!(v.complete_disconnect(1,now));
        assert!(!v.disconnecting);
        assert!(v.receive(2,true,now));
        assert!(!v.accepted);
    }
    #[test] fn resumed_report_after_stall_requires_new_consent(){
        let now=Instant::now();
        let mut v=SessionView::default();
        v.receive(1,true,now);
        v.accepted=true;
        let later=now+MAX_REPORT_AGE+Duration::from_millis(1);
        assert!(v.receive(1,true,later));
        assert!(v.fresh(later));
        assert!(!v.accepted);
        v.accepted=true;
        v.invalidate();
        assert!(!v.can_apply(false,later));
        assert!(!v.fresh(later));
    }
    #[test] fn stale_report_cannot_authorize_apply(){
        let now=Instant::now();
        let mut v=SessionView::default();
        v.receive(1,true,now);
        v.accepted=true;
        assert!(!v.can_apply(true,now));
        assert!(!v.can_apply(false,now+MAX_REPORT_AGE+Duration::from_millis(1)));
        assert!(v.receive(1,false,now+MAX_REPORT_AGE));
        assert!(!v.accepted);
        assert!(!v.fresh(now+MAX_REPORT_AGE));
    }
}
