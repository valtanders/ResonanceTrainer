//! One active 1.0+ trainer per application data directory. The OS releases
//! the lock when the handle closes, including after abnormal process exit.
use crate::settings;
use std::{fs::{self,File,OpenOptions,TryLockError},path::Path};

pub struct InstanceGuard {
    _file:File,
}

pub fn acquire()->Result<InstanceGuard,String>{
    let dir=settings::app_dir().ok_or("No se encontró APPDATA / APPDATA not found.")?;
    acquire_at(&dir)
}
fn acquire_at(dir:&Path)->Result<InstanceGuard,String>{
    let fail=|e:std::io::Error|format!("No se pudo proteger la instancia / Could not protect the instance: {e}");
    fs::create_dir_all(dir).map_err(fail)?;
    // Keep the lock file across runs (deleting it would create a race with
    // another opener). No user data is written to this file.
    let file=OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .open(dir.join("instance.lock")).map_err(fail)?;
    match file.try_lock(){
        Ok(())=>Ok(InstanceGuard{_file:file}),
        Err(TryLockError::WouldBlock)=>Err("Ya hay una instancia abierta. Cerrala primero. / Another instance is already running. Close it first.".into()),
        Err(TryLockError::Error(e))=>Err(fail(e)),
    }
}

pub fn show_error(message:&str){
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW,MB_OK,MB_ICONWARNING};
    let caption:Vec<u16>="Resonance Trainer".encode_utf16().chain(std::iter::once(0)).collect();
    let body:Vec<u16>=message.encode_utf16().chain(std::iter::once(0)).collect();
    // Both strings are NUL-terminated and live through the call.
    unsafe{MessageBoxW(std::ptr::null_mut(),body.as_ptr(),caption.as_ptr(),MB_OK|MB_ICONWARNING);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn competing_instance_is_rejected_and_lock_releases_on_drop(){
        let dir=std::env::temp_dir().join(format!("resonance-instance-test-{}-{}",std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let guard=acquire_at(&dir).unwrap();
        assert!(acquire_at(&dir).is_err());
        drop(guard);
        let guard=acquire_at(&dir).unwrap();
        drop(guard);
        assert!(dir.join("instance.lock").is_file());
        fs::remove_dir_all(dir).unwrap();
    }
}
