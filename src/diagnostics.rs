// Registro local acotado. No vuelca memoria del proceso ni archivos de guardado.
use std::{fs,io::{self,Write},path::{Path,PathBuf},time::{SystemTime,UNIX_EPOCH}};
const MAX_BYTES:u64=512*1024;
pub fn path()->Option<PathBuf>{crate::settings::app_dir().map(|p|p.join("trainer.log"))}
pub fn append(event:&str)->Result<(),String>{
    let file=path().ok_or("No se encontró APPDATA para el registro")?;
    append_at(&file,event).map_err(|e|format!("No se pudo escribir el registro: {e}"))
}
fn append_at(file:&Path,event:&str)->io::Result<()>{
    let parent=file.parent().ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"Ruta inválida"))?;
    fs::create_dir_all(parent)?;
    let timestamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    // Evita entradas multilínea y limita mensajes inesperadamente grandes.
    let message:String=event.chars().take(4000).map(|c|if c.is_control(){' '}else{c}).collect();
    let line=format!("{timestamp} | {message}\n");
    if fs::metadata(file).map(|m|m.len().saturating_add(line.len() as u64)>MAX_BYTES).unwrap_or(false){
        let previous=file.with_extension("previous.log");
        if previous.exists(){fs::remove_file(&previous)?;}
        fs::rename(file,&previous)?;
    }
    let mut writer=fs::OpenOptions::new().create(true).append(true).open(file)?;
    writer.write_all(line.as_bytes())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn rotates_and_neutralizes_newlines(){
        let dir=std::env::temp_dir().join(format!("resonance-log-test-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&dir).unwrap();
        let file=dir.join("trainer.log");
        fs::write(&file,vec![b'x';MAX_BYTES as usize]).unwrap();
        append_at(&file,"error\nsecond line").unwrap();
        assert!(file.with_extension("previous.log").exists());
        let text=fs::read_to_string(&file).unwrap();
        assert_eq!(text.lines().count(),1);
        assert!(text.contains("error second line"));
        fs::remove_dir_all(dir).unwrap();
    }
}
