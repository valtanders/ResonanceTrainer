// Configuración y validación pura, sin dependencia de Windows.
pub const ACTION_LABELS:[&str;6]=[
    "Marcar / desmarcar EXP","Marcar / desmarcar Gil","Marcar / desmarcar PD",
    "Aplicar selección","Desactivar todo","Minimizar / restaurar",
];
pub const MOD_NAMES:[&str;8]=[
    "Sin modificadores","Alt","Ctrl","Ctrl + Alt",
    "Shift","Alt + Shift","Ctrl + Shift","Ctrl + Alt + Shift",
];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Binding{
    pub key:u8, // F1..F11 (legacy encoding), ASCII A..Z / 0..9. F12 reservado.
    pub modifiers:u8, // bit 0 Alt, bit 1 Ctrl, bit 2 Shift
}
impl Binding{
    pub fn valid(self)->bool{
        self.modifiers<8 && ((1..=11).contains(&self.key)
            || ((self.key.is_ascii_uppercase() || self.key.is_ascii_digit()) && self.modifiers & 3 != 0))
    }
    pub fn key_label(self)->String{
        if (1..=11).contains(&self.key){format!("F{}",self.key)}
        else if self.key.is_ascii_uppercase()||self.key.is_ascii_digit(){char::from(self.key).to_string()}
        else{"?".into()}
    }
    pub fn label(self)->String{
        if self.modifiers==0{self.key_label()}
        else{format!("{} + {}",MOD_NAMES.get(self.modifiers as usize).unwrap_or(&"?"),self.key_label())}
    }
    pub fn vk(self)->u32{
        if (1..=11).contains(&self.key){0x70+u32::from(self.key-1)}
        else{u32::from(self.key)}
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HotkeyConfig{
    pub enabled:bool,
    pub bindings:[Binding;6],
}
impl Default for HotkeyConfig{
    fn default()->Self{Self{
        enabled:false,
        bindings:std::array::from_fn(|i|Binding{key:6+i as u8,modifiers:0}),
    }}
}
impl HotkeyConfig{
    pub fn validate(self)->Result<(),String>{
        for (i,b) in self.bindings.iter().enumerate(){
            if !b.valid(){
                if (b.key.is_ascii_uppercase()||b.key.is_ascii_digit())&&b.modifiers<8{
                    return Err(format!("Letras y números requieren Ctrl o Alt: {}",ACTION_LABELS[i]));
                }
                return Err(format!("Tecla inválida: {}",ACTION_LABELS[i]));
            }
            if let Some(j)=self.bindings[..i].iter().position(|earlier|earlier==b){
                return Err(format!("{} está repetido en {} y {}.",b.label(),ACTION_LABELS[j],ACTION_LABELS[i]));
            }
        }
        Ok(())
    }
    pub fn encode_bindings(self)->String{
        self.bindings.iter().map(|b|format!("{}:{}",b.key,b.modifiers))
            .collect::<Vec<_>>().join(",")
    }
    pub fn parse_bindings(text:&str)->Option<[Binding;6]>{
        let list:Vec<Binding>=text.split(',').map(|part|{
            let (key,modifiers)=part.trim().split_once(':')?;
            Some(Binding{key:key.parse().ok()?,modifiers:modifiers.parse().ok()?})
        }).collect::<Option<Vec<_>>>()?;
        let bindings:[Binding;6]=list.try_into().ok()?;
        Self{enabled:false,bindings}.validate().ok()?;
        Some(bindings)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn default_mapping_and_opt_in(){
        let cfg=HotkeyConfig::default();
        assert!(!cfg.enabled);
        assert_eq!(cfg.bindings.map(|b|b.key),[6,7,8,9,10,11]);
        assert_eq!(cfg.bindings[0].vk(),0x75);
        assert!(cfg.validate().is_ok());
    }
    #[test] fn extended_keys_require_ctrl_or_alt_and_roundtrip(){
        let mut cfg=HotkeyConfig::default();
        cfg.bindings[0]=Binding{key:b'E',modifiers:2};
        cfg.bindings[1]=Binding{key:b'5',modifiers:5};
        assert!(cfg.validate().is_ok());
        assert_eq!(cfg.bindings[0].vk(),0x45);
        assert_eq!(cfg.bindings[1].vk(),0x35);
        assert_eq!(cfg.bindings[0].label(),"Ctrl + E");
        assert_eq!(cfg.bindings[1].label(),"Alt + Shift + 5");
        assert_eq!(HotkeyConfig::parse_bindings(&cfg.encode_bindings()),Some(cfg.bindings));
        for key in [b'A',b'0']{
            for modifiers in [0,4]{
                assert!(!Binding{key,modifiers}.valid());
            }
        }
        cfg.bindings[2]=cfg.bindings[0];
        assert!(cfg.validate().is_err());
        assert!(HotkeyConfig::parse_bindings("65:0,7:0,8:0,9:0,10:0,11:0").is_none());
        assert!(HotkeyConfig::parse_bindings("6:0,7:0,8:0,9:0,10:0,11:0").is_some());
    }
    #[test] fn roundtrip_and_duplicate_detection(){
        let mut cfg=HotkeyConfig::default();
        cfg.bindings[0].modifiers=2;
        assert_eq!(HotkeyConfig::parse_bindings(&cfg.encode_bindings()),Some(cfg.bindings));
        cfg.bindings[1]=cfg.bindings[0];
        assert!(cfg.validate().is_err());
        assert_eq!(HotkeyConfig::parse_bindings(&cfg.encode_bindings()),None);
        assert!(HotkeyConfig::parse_bindings("6:0,7:0,8:0,9:0,10:0,12:0").is_none());
        assert!(HotkeyConfig::parse_bindings("6:8,7:0,8:0,9:0,10:0,11:0").is_none());
        assert!(HotkeyConfig::parse_bindings("6:0").is_none());
    }
}
