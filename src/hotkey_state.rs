// Estado compartido entre GUI, registro de teclas y worker.
// La selección es una preferencia; nunca es una solicitud de escritura.
use crate::{hotkey_config::HotkeyConfig,rewards::Multipliers,session_view::SessionView,settings::Preferences};
use std::{sync::{Arc,Mutex,MutexGuard},time::{Instant,Duration}};

#[derive(Clone,Debug,PartialEq,Eq)]
pub enum Registration{
    Disabled,
    Pending,
    Registered,
    Unavailable(String),
}
#[derive(Debug)]
pub struct HotkeyState{
    pub preferences:Preferences,
    pub session:SessionView,
    pub busy:bool,
    pub registration:[Registration;6],
    pub revision:u64,
}
pub type Shared=Arc<Mutex<HotkeyState>>;
pub fn lock(shared:&Shared)->MutexGuard<'_,HotkeyState>{
    shared.lock().unwrap_or_else(|e|e.into_inner())
}
pub fn new_shared(preferences:Preferences)->Shared{
    Arc::new(Mutex::new(HotkeyState{
        preferences,session:SessionView::default(),busy:false,
        registration:std::array::from_fn(|_|if preferences.hotkeys.enabled{Registration::Pending}else{Registration::Disabled}),
        revision:0,
    }))
}
impl HotkeyState{
    pub fn update_registration(&mut self,config:HotkeyConfig){
        self.preferences.hotkeys=config;
        self.revision=self.revision.wrapping_add(1);
        self.registration=std::array::from_fn(|_|if config.enabled{Registration::Pending}else{Registration::Disabled});
    }
    // El GUI sólo puede consentir la sesión que el worker sigue validando.
    pub fn sync_consent(&mut self,ui:&SessionView,now:Instant){
        if ui.disconnecting{
            self.session.begin_disconnect();
            return;
        }
        if ui.id==self.session.id{
            self.session.accepted=ui.accepted&&ui.fresh(now)&&self.session.fresh(now);
        }else{
            self.session.accepted=false;
        }
    }
    pub fn toggle_selection(&mut self,index:usize)->Option<bool>{
        let item=self.preferences.selection.get_mut(index)?;
        item.enabled=!item.enabled;
        Some(item.enabled)
    }
    pub fn apply_selection(&self,now:Instant)->Option<(u64,Multipliers)>{
        if self.preferences.hotkeys.enabled&&self.session.can_apply(self.busy,now){
            Some((self.session.id,self.preferences.multipliers()))
        }else{None}
    }
    pub fn authorize_queued_apply(&self,session:u64,pressed:Instant,now:Instant,hotkey:bool)->bool{
        now.saturating_duration_since(pressed)<=Duration::from_secs(2)
            && (!hotkey||self.preferences.hotkeys.enabled) && self.session.id==session
            && self.session.can_apply(self.busy,now)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn toggles_are_independent_preferences(){
        let shared=new_shared(Preferences::default());
        let mut state=lock(&shared);
        state.preferences.selection[0].value=5;
        state.preferences.selection[1].value=7;
        state.preferences.selection[2].value=9;
        assert_eq!(state.toggle_selection(0),Some(true));
        assert_eq!(state.preferences.multipliers(),Multipliers{exp:5,gil:1,mrp:1});
        assert_eq!(state.toggle_selection(2),Some(true));
        assert_eq!(state.preferences.multipliers(),Multipliers{exp:5,gil:1,mrp:9});
        assert_eq!(state.toggle_selection(0),Some(false));
        assert_eq!(state.preferences.selection[0].value,5);
        assert_eq!(state.toggle_selection(6),None);
        assert!(state.apply_selection(Instant::now()).is_none());
    }
    #[test] fn queued_button_requires_current_consent_but_not_global_hotkeys(){
        let now=Instant::now();
        let shared=new_shared(Preferences::default());
        let mut state=lock(&shared);
        state.session.receive(1,true,now);
        assert!(!state.authorize_queued_apply(1,now,now,false));
        state.session.accepted=true;
        assert!(state.authorize_queued_apply(1,now,now,false));
        assert!(!state.authorize_queued_apply(1,now,now,true));
        assert!(!state.authorize_queued_apply(1,now,now+Duration::from_secs(3),false));
        assert!(!state.authorize_queued_apply(2,now,now,false));
        state.busy=true;
        assert!(!state.authorize_queued_apply(1,now,now,false));
        state.busy=false;
        state.session.begin_disconnect();
        assert!(!state.authorize_queued_apply(1,now,now,false));
    }
    #[test] fn f9_requires_enabled_hotkeys_current_consent_and_fresh_report(){
        let now=Instant::now();
        let shared=new_shared(Preferences::default());
        let mut state=lock(&shared);
        state.preferences.hotkeys.enabled=true;
        state.session.receive(1,true,now);
        assert!(state.apply_selection(now).is_none());
        let mut ui=SessionView::default();
        ui.receive(1,true,now);ui.accepted=true;
        state.sync_consent(&ui,now);
        state.toggle_selection(0);
        assert_eq!(state.apply_selection(now),Some((1,Multipliers{exp:2,gil:1,mrp:1})));
        assert!(state.authorize_queued_apply(1,now,now,true));
        assert!(!state.authorize_queued_apply(1,now,now+Duration::from_secs(3),true));
        state.busy=true;assert!(state.apply_selection(now).is_none());
        state.busy=false;
        state.session.receive(2,true,now);
        state.sync_consent(&ui,now);
        assert!(state.apply_selection(now).is_none());
        assert!(!state.authorize_queued_apply(1,now,now,true));
        ui.receive(2,true,now);ui.accepted=true;
        state.sync_consent(&ui,now);
        assert!(state.apply_selection(now).is_some());
        ui.begin_disconnect();state.sync_consent(&ui,now);
        assert!(state.apply_selection(now).is_none());
        assert!(!state.authorize_queued_apply(2,now,now,true));
    }
}
