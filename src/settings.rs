// Preferencias de interfaz. Nunca persiste una solicitud de escritura activa.
use crate::{rewards::Multipliers,hotkey_config::HotkeyConfig,i18n::Language};
use std::{fs,io::{self,Read,Write},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};

pub const PRESETS:[u32;6]=[2,5,10,25,50,100];
static TEMP_SEQUENCE:AtomicU64=AtomicU64::new(0);
const MAX_SETTINGS_BYTES:u64=64*1024;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Selection { pub enabled:bool, pub value:u32 }
impl Selection {
    pub fn new(value:u32,enabled:bool)->Self {Self{value:value.clamp(1,100),enabled}}
    pub fn multiplier(self)->u32{if self.enabled{self.value}else{1}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Preferences {
    pub selection:[Selection;3],
    pub auto_reconnect:bool,
    pub compact:bool,
    pub always_on_top:bool,
    pub hotkeys:HotkeyConfig,
    pub language:Language,
}
impl Default for Preferences {
    fn default()->Self {Self{selection:[Selection::new(2,false);3],auto_reconnect:true,compact:false,always_on_top:false,hotkeys:HotkeyConfig::default(),language:Language::default()}}
}
impl Preferences {
    pub fn multipliers(self)->Multipliers {
        Multipliers{exp:self.selection[0].multiplier(),gil:self.selection[1].multiplier(),mrp:self.selection[2].multiplier()}
    }
    // Los perfiles rápidos sólo modifican la selección visual: Aplicar requiere
    // consentimiento y una conexión nueva validada.
    pub fn preset(&mut self,m:u32){
        self.selection=[Selection::new(m,m>1);3];
    }
    pub fn parse(text:&str)->Self {
        let mut result=Self::default();
        let mut invalid_hotkeys=false;
        for (i,line) in text.lines().enumerate(){
            let trimmed=line.trim();
            if i<3 {
                let parts:Vec<_>=trimmed.split_whitespace().collect();
                if parts.len()==2 {
                    if let (Ok(v),Some(enabled))=(parts[0].parse::<u32>(),parse_bool(parts[1])){
                        result.selection[i]=Selection::new(v,enabled);
                    }
                }
            }else if let Some((key,value))=trimmed.split_once('='){
                if key.trim()=="language"{
                    result.language=Language::parse(value.trim());
                }else if key.trim()=="hotkeys_bindings"{
                    match HotkeyConfig::parse_bindings(value.trim()){
                        Some(bindings)=>result.hotkeys.bindings=bindings,
                        None=>invalid_hotkeys=true,
                    }
                }else if let Some(v)=parse_bool(value.trim()){
                    match key.trim(){
                        "auto_reconnect"=>result.auto_reconnect=v,
                        "compact"=>result.compact=v,
                        "always_on_top"=>result.always_on_top=v,
                        "hotkeys_enabled"=>result.hotkeys.enabled=v,
                        _=>{}
                    }
                }
            }
        }
        if invalid_hotkeys||result.hotkeys.validate().is_err(){result.hotkeys=HotkeyConfig::default();}
        result
    }
    // Conserva el formato de las primeras tres líneas de v0.3.1.
    pub fn encode(self)->String {
        let lines:Vec<_>=self.selection.iter().map(|s|format!("{} {}\n",s.value,if s.enabled{1}else{0})).collect();
        format!("{}auto_reconnect={}\ncompact={}\nalways_on_top={}\nhotkeys_enabled={}\nhotkeys_bindings={}\nlanguage={}\n",lines.concat(),
            if self.auto_reconnect{1}else{0},if self.compact{1}else{0},if self.always_on_top{1}else{0},
            if self.hotkeys.enabled{1}else{0},self.hotkeys.encode_bindings(),self.language.code())
    }
}
fn parse_bool(s:&str)->Option<bool>{match s{"1"|"true"=>Some(true),"0"|"false"=>Some(false),_=>None}}
pub fn app_dir()->Option<PathBuf>{std::env::var_os("APPDATA").map(|p|PathBuf::from(p).join("ResonanceTrainer"))}
pub fn config_path()->Option<PathBuf>{app_dir().map(|p|p.join("settings.txt"))}
pub fn load()->Result<Preferences,String>{
    let path=config_path().ok_or("No se encontró APPDATA")?;
    load_at(&path).map_err(|e|format!("No se pudieron leer las preferencias: {e}"))
}
// Read at most the limit plus one byte, even if the file grows while reading.
// A missing file is a normal first launch; other failures are not.
fn read_settings(path:&Path)->io::Result<Option<String>>{
    let file=match fs::File::open(path){
        Ok(file)=>file,
        Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(None),
        Err(e)=>return Err(e),
    };
    let mut bytes=Vec::new();
    file.take(MAX_SETTINGS_BYTES+1).read_to_end(&mut bytes)?;
    if bytes.len() as u64>MAX_SETTINGS_BYTES{
        return Err(io::Error::new(io::ErrorKind::InvalidData,"settings.txt exceeds 64 KiB"));
    }
    String::from_utf8(bytes).map(Some).map_err(|e|io::Error::new(io::ErrorKind::InvalidData,e))
}
fn load_at(path:&Path)->io::Result<Preferences>{
    Ok(read_settings(path)?.map_or_else(Preferences::default,|text|Preferences::parse(&text)))
}
pub fn save(prefs:Preferences)->Result<(),String>{
    let path=config_path().ok_or("No se encontró APPDATA")?;
    save_at(&path,prefs).map_err(|e|format!("No se pudieron guardar las preferencias: {e}"))
}
fn save_at(path:&Path,prefs:Preferences)->io::Result<()>{
    let encoded=prefs.encode();
    // Do not replace an oversized, unreadable or non-UTF-8 file. All save
    // callers (GUI, hotkeys and shutdown) use this same guarded path.
    // Identical preferences need no rewrite or fsync.
    if read_settings(path)?.as_deref()==Some(encoded.as_str()){return Ok(());}
    write_atomic(path,encoded.as_bytes())
}

// Shared by settings and named profiles; never alter the previous file on a failed write.
pub(crate) fn write_atomic(path:&Path,contents:&[u8])->io::Result<()>{
    let parent=path.parent().ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"Ruta inválida"))?;
    fs::create_dir_all(parent)?;
    let serial=TEMP_SEQUENCE.fetch_add(1,Ordering::Relaxed);
    let temp=parent.join(format!("resonance.{}.{}.tmp",std::process::id(),serial));
    // Crea un archivo nuevo; si falla la escritura, no se toca el anterior.
    let mut file=fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
    let result=(||{
        file.write_all(contents)?;
        file.sync_all()?;
        // Cerrar antes de renombrar en Windows.
        drop(file);
        fs::rename(&temp,path)
    })();
    if result.is_err(){let _=fs::remove_file(&temp);}
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn legacy_migration_and_round_trip(){
        let old=Preferences::parse("5 1\r\n8 0\r\n10 1\r\n");
        assert_eq!(old.multipliers(),Multipliers{exp:5,gil:1,mrp:10});
        assert!(old.auto_reconnect);
        assert!(!old.compact);
        assert!(!old.always_on_top);
        assert!(!old.hotkeys.enabled);
        assert_eq!(old.language,Language::Spanish);
        let mut changed=old;changed.auto_reconnect=false;changed.compact=true;changed.always_on_top=true;
        changed.language=Language::English;
        changed.hotkeys.enabled=true;changed.hotkeys.bindings[0].modifiers=2;
        assert_eq!(Preferences::parse(&changed.encode()),changed);
    }
    #[test] fn language_migration_and_fallback(){
        for code in ["es","bad",""]{
            let p=Preferences::parse(&format!("5 1\n8 0\n10 1\nlanguage={code}\n"));
            assert_eq!(p.language,Language::Spanish);
            assert_eq!(p.multipliers(),Multipliers{exp:5,gil:1,mrp:10});
        }
        let p=Preferences::parse("5 1\n8 0\n10 1\nlanguage=en\n");
        assert_eq!(p.language,Language::English);
        assert_eq!(Preferences::parse(&p.encode()),p);
    }
    #[test] fn extended_hotkeys_keep_legacy_settings_format(){
        let mut prefs=Preferences::default();
        prefs.hotkeys.enabled=true;
        prefs.hotkeys.bindings[0]=crate::hotkey_config::Binding{key:b'E',modifiers:2};
        prefs.hotkeys.bindings[1]=crate::hotkey_config::Binding{key:b'5',modifiers:1};
        prefs.selection[2]=Selection::new(30,false);
        assert_eq!(Preferences::parse(&prefs.encode()),prefs);
    }
    #[test] fn malformed_settings_are_safe(){
        let p=Preferences::parse("500 1\nwrong 1\n10 invalid\nauto_reconnect=bad\n");
        assert_eq!(p.selection[0],Selection::new(100,true));
        assert_eq!(p.selection[1],Selection::new(2,false));
        assert_eq!(p.selection[2],Selection::new(2,false));
        assert!(p.auto_reconnect);
    }
    #[test] fn invalid_hotkeys_disable_global_registration(){
        let p=Preferences::parse("5 1\n5 1\n5 1\nhotkeys_enabled=1\nhotkeys_bindings=6:0,6:0,8:0,9:0,10:0,11:0\n");
        assert!(!p.hotkeys.enabled);
        assert_eq!(p.hotkeys,HotkeyConfig::default());
    }
    #[test] fn profiles_and_individual_channels(){
        let mut p=Preferences::default();
        for m in PRESETS {
            p.preset(m);
            assert_eq!(p.multipliers(),Multipliers{exp:m,gil:m,mrp:m});
        }
        p.selection[1].enabled=false;
        assert_eq!(p.multipliers(),Multipliers{exp:100,gil:1,mrp:100});
        p.preset(1);
        assert_eq!(p.multipliers(),Multipliers::default());
    }
    #[test] fn unreadable_encoding_and_oversized_preferences_are_preserved(){
        let dir=std::env::temp_dir().join(format!("resonance-settings-invalid-{}-{}",std::process::id(),TEMP_SEQUENCE.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir(&dir).unwrap();
        let path=dir.join("settings.txt");
        assert_eq!(load_at(&path).unwrap(),Preferences::default());
        for bytes in [vec![0xff,0xfe],vec![b'x';MAX_SETTINGS_BYTES as usize+1]]{
            fs::write(&path,&bytes).unwrap();
            assert!(load_at(&path).is_err());
            assert!(save_at(&path,Preferences::default()).is_err());
            assert_eq!(fs::read(&path).unwrap(),bytes);
        }
        // Recovery after explicitly moving the unreadable file away.
        fs::rename(&path,dir.join("settings.backup")).unwrap();
        save_at(&path,Preferences::default()).unwrap();
        assert_eq!(load_at(&path).unwrap(),Preferences::default());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn identical_preferences_skip_rewrite(){
        let dir=std::env::temp_dir().join(format!("resonance-settings-unchanged-{}-{}",std::process::id(),TEMP_SEQUENCE.fetch_add(1,Ordering::Relaxed)));
        let path=dir.join("settings.txt");
        let prefs=Preferences::default();
        save_at(&path,prefs).unwrap();
        let original=fs::metadata(&path).unwrap().modified().unwrap();
        save_at(&path,prefs).unwrap();
        assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(),original);
        fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn atomic_save_replaces_existing_preferences(){
        let dir=std::env::temp_dir().join(format!("resonance-settings-test-{}-{}",std::process::id(),TEMP_SEQUENCE.fetch_add(1,Ordering::Relaxed)));
        let path=dir.join("settings.txt");
        let mut p=Preferences::default();
        save_at(&path,p).unwrap();
        p.preset(25);p.auto_reconnect=false;p.compact=true;p.always_on_top=true;
        save_at(&path,p).unwrap();
        assert_eq!(Preferences::parse(&fs::read_to_string(&path).unwrap()),p);
        fs::remove_dir_all(dir).unwrap();
    }
}
