// Estado puro de reconexión, independiente de Windows y del motor.
pub const MAX_ATTEMPTS:u8=3;
#[derive(Clone,Debug)]
pub struct Watch {
    pub enabled:bool,
    pub armed:bool,
    observed:Option<u32>,
    attempts:u8,
    quarantined:Option<u32>,
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Decision { Wait, Attempt, Exhausted, Quarantined }
impl Watch {
    pub fn new(enabled:bool)->Self{
        Self{enabled,armed:false,observed:None,attempts:0,quarantined:None}
    }
    pub fn manual_start(&mut self){self.armed=true;self.attempts=0;}
    pub fn cancel(&mut self){self.armed=false;}
    pub fn polling(&self)->bool{self.enabled&&self.armed}
    pub fn observe(&mut self,pid:Option<u32>){
        if self.observed!=pid{
            self.observed=pid;
            self.attempts=0;
        }
        // Una búsqueda exitosa que no ve el proceso antiguo elimina la cuarentena.
        // Los errores de enumeración no llaman a observe.
        if self.quarantined!=pid{self.quarantined=None;}
    }
    pub fn decision(&self)->Decision{
        let Some(pid)=self.observed else{return Decision::Wait;};
        if self.quarantined==Some(pid){return Decision::Quarantined;}
        if self.attempts>=MAX_ATTEMPTS{Decision::Exhausted}else{Decision::Attempt}
    }
    pub fn attempted(&mut self){self.attempts=self.attempts.saturating_add(1);}
    pub fn connected(&mut self){self.attempts=0;}
    // No se vuelve a adquirir un proceso vivo que pudo quedar modificado.
    pub fn quarantine(&mut self,pid:u32){
        self.observed=Some(pid);
        self.quarantined=Some(pid);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn manual_disconnect_inhibits_reconnect(){
        let mut w=Watch::new(true);
        assert!(!w.polling());
        w.manual_start();assert!(w.polling());
        w.cancel();assert!(!w.polling());
        w.enabled=false;w.manual_start();assert!(!w.polling());
    }
    #[test] fn bounded_attempts_and_new_process(){
        let mut w=Watch::new(true);
        w.manual_start();w.observe(Some(101));
        for _ in 0..MAX_ATTEMPTS {assert_eq!(w.decision(),Decision::Attempt);w.attempted();}
        assert_eq!(w.decision(),Decision::Exhausted);
        w.observe(Some(101));assert_eq!(w.decision(),Decision::Exhausted);
        w.observe(Some(202));assert_eq!(w.decision(),Decision::Attempt);
    }
    #[test] fn live_error_blocks_even_manual_attempt(){
        let mut w=Watch::new(true);
        w.manual_start();w.observe(Some(101));w.quarantine(101);
        w.manual_start();w.observe(Some(101));assert_eq!(w.decision(),Decision::Quarantined);
        w.observe(None);assert_eq!(w.decision(),Decision::Wait);
        w.observe(Some(202));assert_eq!(w.decision(),Decision::Attempt);
    }
}
