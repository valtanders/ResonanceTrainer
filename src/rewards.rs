#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Multipliers { pub exp: u32, pub gil: u32, pub mrp: u32 }
impl Default for Multipliers { fn default() -> Self { Self{exp:1,gil:1,mrp:1} } }
impl Multipliers {
    pub fn valid(self) -> bool { [self.exp,self.gil,self.mrp].iter().all(|v| (1..=100).contains(v)) }
    pub fn active(self) -> bool { self != Self::default() }
}

// Conserva en espera una solicitud que todavía no tiene una fuente validada.
// Un canal pendiente nunca impide activar o desactivar otro canal.
pub fn ready_multipliers(requested:Multipliers, active:Multipliers, exp_ready:bool, gil_ready:bool, mrp_ready:bool)->Multipliers {
    Multipliers {
        exp: if requested.exp==1 || exp_ready || active.exp>1 {requested.exp} else {1},
        gil: if requested.gil==1 || gil_ready || active.gil>1 {requested.gil} else {1},
        mrp: if requested.mrp==1 || mrp_ready || active.mrp>1 {requested.mrp} else {1},
    }
}

// Sólo es seguro descartar el caché de lectura si esta sesión jamás
// modificó datos, no tiene solicitudes y no existe restauración incierta.
pub fn can_reacquire_read_only(writes:u64,requested:Multipliers,active:Multipliers,uncertain:bool)->bool{
    writes==0 && !requested.active() && !active.active() && !uncertain
}

// El último valor propio nunca se usa como base de una nueva multiplicación.
#[derive(Clone, Copy, Debug)]
pub struct OwnedInt { pub original: i32, pub last: i32, pub conflict: bool }
impl OwnedInt {
    pub fn new(value: i32) -> Self { Self{original:value,last:value,conflict:false} }
    pub fn target(&mut self, current:i32, multiplier:u32) -> Result<Option<i32>,String> {
        if self.conflict { return Err("Campo en conflicto".into()); }
        if current != self.last && current != self.original {
            self.conflict = true;
            return Err("El juego u otro mod cambió el campo".into());
        }
        let target=(self.original as i64).checked_mul(multiplier as i64).ok_or("Desbordamiento")?;
        if !(0..=crate::profile::MAX_REWARD as i64).contains(&target) { return Err("Recompensa fuera del límite de seguridad".into()); }
        let target=target as i32;
        Ok((target!=current).then_some(target))
    }
}

pub fn valid_rate(v:f32) -> bool { v.is_finite() && (0.05..=100.0).contains(&v) }
pub fn scale_rate(base:f32,m:u32) -> f32 { (base * m as f32).min(100.0) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn class_recovery_only_for_pristine_read_only_sessions(){
        let normal=Multipliers::default();
        let scaled=Multipliers{exp:2,gil:2,mrp:2};
        assert!(can_reacquire_read_only(0,normal,normal,false));
        assert!(!can_reacquire_read_only(1,normal,normal,false));
        assert!(!can_reacquire_read_only(0,scaled,normal,false));
        assert!(!can_reacquire_read_only(0,normal,scaled,false));
        assert!(!can_reacquire_read_only(0,normal,normal,true));
    }
    #[test] fn independent_pending_activation() {
        let requested=Multipliers{exp:2,gil:3,mrp:4};
        let none=Multipliers::default();
        let only_exp=ready_multipliers(requested,none,true,false,false);
        assert_eq!(only_exp,Multipliers{exp:2,gil:1,mrp:1});
        let exp_and_mrp=ready_multipliers(requested,only_exp,false,false,true);
        assert_eq!(exp_and_mrp,Multipliers{exp:2,gil:1,mrp:4});
        assert_eq!(ready_multipliers(requested,exp_and_mrp,false,true,true),requested);
        assert_eq!(ready_multipliers(none,requested,false,false,false),none);
    }
    #[test] fn waits_outside_combat() {
        let requested=Multipliers{exp:2,gil:2,mrp:1};
        let none=Multipliers::default();
        assert_eq!(ready_multipliers(requested,none,false,false,false),none);
        assert_eq!(ready_multipliers(requested,none,true,true,false),requested);
    }
    #[test] fn not_compounded_and_restored() {
        let mut field=OwnedInt::new(100);
        let target=field.target(100,5).unwrap().unwrap();
        assert_eq!(target,500); field.last=target;
        assert_eq!(field.target(500,5).unwrap(),None);
        assert_eq!(field.target(500,2).unwrap(),Some(200));
        assert_eq!(field.target(500,1).unwrap(),Some(100));
    }
    #[test] fn conflict() {
        let mut field=OwnedInt::new(100); field.last=500;
        assert!(field.target(123,2).is_err());
        assert!(field.target(500,1).is_err());
    }
    #[test] fn all_presets_are_exact_and_not_compounded(){
        let mut exp=OwnedInt::new(630);
        let mut gil=OwnedInt::new(660);
        for m in [2,5,10,25,50,100,1]{
            let e=exp.target(exp.last,m).unwrap().unwrap_or(exp.last);
            let g=gil.target(gil.last,m).unwrap().unwrap_or(gil.last);
            assert_eq!(e,630*m as i32);
            assert_eq!(g,660*m as i32);
            exp.last=e;gil.last=g;
            assert_eq!(exp.target(e,m).unwrap(),None);
            assert_eq!(gil.target(g,m).unwrap(),None);
        }
        assert_eq!(exp.last,630);assert_eq!(gil.last,660);
    }
    #[test] fn mrp_cap_across_presets(){
        for m in [2,5,10,25,50,100]{
            assert_eq!(scale_rate(1.5,m),(1.5*m as f32).min(100.0));
        }
        assert_eq!(scale_rate(1.5,100),100.0);
    }
    #[test] fn limits() {
        let mut field=OwnedInt::new(99_000_000);
        assert!(field.target(99_000_000,100).is_err());
        assert!(!valid_rate(f32::NAN)); assert_eq!(scale_rate(2.0,5),10.0);
        assert_eq!(scale_rate(4.0,100),100.0);
    }
}
