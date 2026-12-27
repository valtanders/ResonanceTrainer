use std::{ffi::c_void, mem::{size_of,zeroed}, path::PathBuf};
use windows_sys::Win32::{
    Foundation::{CloseHandle,GetLastError,ERROR_NO_MORE_FILES,HANDLE,INVALID_HANDLE_VALUE},
    System::{
        Diagnostics::{
            Debug::{ReadProcessMemory,WriteProcessMemory},
            ToolHelp::{CreateToolhelp32Snapshot,Process32FirstW,Process32NextW,Module32FirstW,Module32NextW,PROCESSENTRY32W,MODULEENTRY32W,TH32CS_SNAPPROCESS,TH32CS_SNAPMODULE,TH32CS_SNAPMODULE32},
        },
        Threading::{OpenProcess,GetExitCodeProcess,PROCESS_QUERY_INFORMATION,PROCESS_VM_READ,PROCESS_VM_WRITE,PROCESS_VM_OPERATION},
    },
};

pub struct Handle(HANDLE);
impl Drop for Handle { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
fn err(action:&str)->String { format!("{action}: {}",std::io::Error::last_os_error()) }
fn wide(s:&[u16])->String { String::from_utf16_lossy(&s[..s.iter().position(|v|*v==0).unwrap_or(s.len())]) }
fn snapshot(flags:u32,pid:u32)->Result<Handle,String> {
    let h=unsafe{CreateToolhelp32Snapshot(flags,pid)};
    if h==INVALID_HANDLE_VALUE || h.is_null(){ Err(err("No se pudo enumerar Windows")) } else {Ok(Handle(h))}
}
pub struct Process { handle:Handle, pub pid:u32,pub base:usize,pub size:usize,pub path:PathBuf }
impl Process {
    // Consulta barata, sin abrir el proceso ni buscar firmas.
    pub fn probe_pid()->Result<Option<u32>,String>{
        let snap=snapshot(TH32CS_SNAPPROCESS,0)?;
        let mut entry:PROCESSENTRY32W=unsafe{zeroed()};
        entry.dwSize=size_of::<PROCESSENTRY32W>() as u32;
        let mut found=Vec::new();
        let mut ok=unsafe{Process32FirstW(snap.0,&mut entry)};
        if ok==0{return Err(err("No se pudo enumerar la lista de procesos"));}
        while ok!=0 {
            if wide(&entry.szExeFile).eq_ignore_ascii_case(crate::profile::EXE){found.push(entry.th32ProcessID);}
            ok=unsafe{Process32NextW(snap.0,&mut entry)};
        }
        if unsafe{GetLastError()}!=ERROR_NO_MORE_FILES{
            return Err(err("Enumeración de procesos incompleta"));
        }
        match found.as_slice(){
            []=>Ok(None),
            [pid]=>Ok(Some(*pid)),
            _=>Err("Hay más de una instancia del juego. Cerrá las adicionales.".into()),
        }
    }
    pub fn find()->Result<Self,String>{
        let pid=Self::probe_pid()?.ok_or("Abrí el juego y volvé a detectar.")?;
        // No se escribe al detectar. Se solicitan permisos sólo sobre este proceso.
        let raw=unsafe{OpenProcess(PROCESS_QUERY_INFORMATION|PROCESS_VM_READ|PROCESS_VM_WRITE|PROCESS_VM_OPERATION,0,pid)};
        if raw.is_null(){return Err(err("No se pudo abrir el juego; usá el mismo nivel de permisos que Steam"));}
        let handle=Handle(raw);
        let modules=snapshot(TH32CS_SNAPMODULE|TH32CS_SNAPMODULE32,pid)?;
        let mut m:MODULEENTRY32W=unsafe{zeroed()};
        m.dwSize=size_of::<MODULEENTRY32W>() as u32;
        let mut ok=unsafe{Module32FirstW(modules.0,&mut m)};
        while ok!=0 {
            if wide(&m.szModule).eq_ignore_ascii_case(crate::profile::EXE){
                let p=Self{handle,pid,base:m.modBaseAddr as usize,size:m.modBaseSize as usize,path:PathBuf::from(wide(&m.szExePath))};
                if p.alive(){return Ok(p);} else {return Err("El juego se cerró durante la detección.".into());}
            }
            ok=unsafe{Module32NextW(modules.0,&mut m)};
        }
        Err("No se encontró el módulo x64.".into())
    }
    pub fn alive(&self)->bool {let mut code=0u32; unsafe{GetExitCodeProcess(self.handle.0,&mut code)!=0 && code==259}}
    pub fn read(&self,addr:usize,buf:&mut [u8])->Result<(),String>{
        if !pointer(addr) || addr.checked_add(buf.len()).is_none(){return Err("Dirección de lectura inválida".into());}
        let mut n=0usize;
        let ok=unsafe{ReadProcessMemory(self.handle.0,addr as *const c_void,buf.as_mut_ptr() as *mut c_void,buf.len(),&mut n)};
        if ok==0 || n!=buf.len(){Err(err(&format!("Lectura incompleta en 0x{addr:X}")))}else{Ok(())}
    }
    pub fn bytes(&self,addr:usize,len:usize)->Result<Vec<u8>,String>{
        let mut b=vec![0u8;len]; self.read(addr,&mut b)?;Ok(b)
    }
    pub fn u16(&self,addr:usize)->Result<u16,String> {let mut b=[0;2];self.read(addr,&mut b)?;Ok(u16::from_le_bytes(b))}
    pub fn u32(&self,addr:usize)->Result<u32,String> {let mut b=[0;4];self.read(addr,&mut b)?;Ok(u32::from_le_bytes(b))}
    pub fn ptr(&self,addr:usize)->Result<usize,String> {let mut b=[0;8];self.read(addr,&mut b)?;Ok(u64::from_le_bytes(b) as usize)}
    pub fn write4(&self,addr:usize,data:[u8;4])->Result<(),String>{
        if !pointer(addr) || addr%4!=0 {return Err("Dirección de escritura inválida".into());}
        let mut n=0usize;
        let ok=unsafe{WriteProcessMemory(self.handle.0,addr as *mut c_void,data.as_ptr() as *const c_void,4,&mut n)};
        if ok==0 || n!=4{Err(err("No se pudo escribir el valor"))}else{Ok(())}
    }
}
pub fn pointer(p:usize)->bool { (0x10000..=0x0000_7fff_ffff_ffff).contains(&p) }
pub fn get_u32(b:&[u8],i:usize)->u32 {u32::from_le_bytes(b[i..i+4].try_into().unwrap())}
pub fn get_ptr(b:&[u8],i:usize)->usize {u64::from_le_bytes(b[i..i+8].try_into().unwrap()) as usize}
