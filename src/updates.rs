//! Stable version comparison. Network checks are opt-in and use a fixed
//! official repository endpoint. No downloaded code or automatic installation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionCheck {
    pub latest: String,
    pub newer: bool,
}

// A private repository and a public repository without a stable release can
// both return HTTP 404. Do not infer which case applies from the status alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateOutcome {
    Published(VersionCheck),
    NoPublicStableRelease,
}

fn parse_version(text: &str) -> Option<[u32;3]> {
    let text=text.strip_prefix('v').unwrap_or(text);
    if text.len()>32 { return None; }
    let mut parts=text.split('.');
    let mut result=[0;3];
    for n in &mut result {
        let part=parts.next()?;
        if part.is_empty() || !part.bytes().all(|b|b.is_ascii_digit()) || (part.len()>1 && part.starts_with('0')) {
            return None;
        }
        *n=part.parse().ok()?;
    }
    if parts.next().is_some(){return None;}
    Some(result)
}

pub fn compare(current:&str, latest:&str)->Result<VersionCheck,String>{
    let current=parse_version(current).ok_or("Versión local no válida.")?;
    let version=parse_version(latest).ok_or("GitHub devolvió una versión no reconocida.")?;
    Ok(VersionCheck{latest:format!("{}.{}.{}",version[0],version[1],version[2]),newer:version>current})
}

// Interpret the fixed PowerShell exit protocol separately from the network.
// HTTP statuses are preserved verbatim by the script, and can be tested offline.
fn outcome(current:&str,code:Option<i32>,tag:&str)->Result<UpdateOutcome,String>{
    match code {
        Some(0)=>compare(current,tag).map(UpdateOutcome::Published),
        Some(404)=>Ok(UpdateOutcome::NoPublicStableRelease),
        Some(401)=>Err("GitHub requiere autorización (HTTP 401).".into()),
        Some(403)=>Err("GitHub rechazó la consulta (HTTP 403). Puede ser un límite de la API o una restricción de acceso.".into()),
        Some(429)=>Err("Límite de consultas de GitHub alcanzado (HTTP 429). Reintentá más tarde.".into()),
        Some(code @ 500..=599)=>Err(format!("GitHub no está disponible temporalmente (HTTP {code}).")),
        Some(code @ 300..=499)=>Err(format!("GitHub devolvió una respuesta HTTP {code} no admitida.")),
        Some(3)=>Err("GitHub devolvió una versión no reconocida.".into()),
        Some(2)=>Err("No se pudo consultar GitHub. Revisá la conexión o reintentá más tarde.".into()),
        Some(code)=>Err(format!("La consulta de versiones finalizó con código {code}.")),
        None=>Err("La consulta de versiones se interrumpió.".into()),
    }
}

#[cfg(all(windows,target_pointer_width="64"))]
pub fn fetch(cancel:&std::sync::atomic::AtomicBool)->Result<UpdateOutcome,String>{
    use std::{sync::atomic::Ordering, io::Read, os::windows::process::CommandExt, path::PathBuf, process::{Command,Stdio}, thread, time::{Duration,Instant}};
    // Windows PowerShell ships with supported Windows installations. Use the
    // explicit OS path rather than searching PATH, a fixed script, no profile,
    // no tokens and no user-provided interpolation. No execution-policy bypass.
    const SCRIPT:&str=r#"
$ErrorActionPreference = 'Stop'
try {
    $r = Invoke-RestMethod -Uri 'https://api.github.com/repos/valtanders/ResonanceTrainer/releases/latest' -Method Get -Headers @{'User-Agent'='ResonanceTrainer';'Accept'='application/vnd.github+json'} -UseBasicParsing -TimeoutSec 15 -MaximumRedirection 0
    if ($r.draft -ne $false -or $r.prerelease -ne $false -or $r.tag_name -isnot [string] -or $r.tag_name.Length -gt 33 -or $r.tag_name -notmatch '^v?[0-9]+\.[0-9]+\.[0-9]+$') { exit 3 }
    [Console]::WriteLine($r.tag_name)
    exit 0
} catch {
    # Windows PowerShell 5.1 exposes HTTP failures via WebException.Response.
    # Preserve only the numeric status, never return arbitrary error bodies,
    # headers, credentials or an untrusted URL to the trainer.
    $failure = $_.Exception
    while ($null -ne $failure) {
        if ($failure -is [System.Net.WebException] -and $null -ne $failure.Response -and $failure.Response -is [System.Net.HttpWebResponse]) {
            $httpStatus = [int] $failure.Response.StatusCode
            if ($httpStatus -ge 300 -and $httpStatus -le 599) { exit $httpStatus }
        }
        $failure = $failure.InnerException
    }
    exit 2
}
"#;
    if cancel.load(Ordering::Acquire){return Err("La consulta de versiones se interrumpió.".into());}
    let system_root=std::env::var_os("SystemRoot").ok_or("No se encontró Windows PowerShell.")?;
    let exe=PathBuf::from(system_root).join("System32").join("WindowsPowerShell").join("v1.0").join("powershell.exe");
    if !exe.is_absolute() || !exe.is_file(){return Err("No se encontró Windows PowerShell.".into());}
    const CREATE_NO_WINDOW:u32=0x08000000;
    let mut child=Command::new(exe)
        .args(["-NoLogo","-NoProfile","-NonInteractive","-Command",SCRIPT])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW).spawn()
        .map_err(|e|format!("No se pudo iniciar la consulta: {e}"))?;
    let deadline=Instant::now()+Duration::from_secs(22);
    let status=loop {
        if cancel.load(Ordering::Acquire){
            let _=child.kill(); let _=child.wait();
            return Err("La consulta de versiones se interrumpió.".into());
        }
        match child.try_wait(){
            Ok(Some(status))=>break status,
            Ok(None) if Instant::now()<deadline=>thread::sleep(Duration::from_millis(100)),
            Ok(None)=>{
                let _=child.kill(); let _=child.wait();
                return Err("La consulta de versiones agotó el tiempo de espera.".into());
            }
            Err(e)=>{
                let _=child.kill(); let _=child.wait();
                return Err(format!("No se pudo comprobar la versión: {e}"));
            }
        }
    };
    if !status.success(){
        return outcome(env!("CARGO_PKG_VERSION"),status.code(),"");
    }
    let mut bytes=Vec::new();
    let stdout=child.stdout.take().ok_or("No se recibió una versión.")?;
    stdout.take(128).read_to_end(&mut bytes).map_err(|e|format!("No se pudo comprobar la versión: {e}"))?;
    let tag=std::str::from_utf8(&bytes).map_err(|_|"GitHub devolvió una versión no reconocida.")?;
    outcome(env!("CARGO_PKG_VERSION"),status.code(),tag.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compares_numeric_stable_versions() {
        assert!(compare("0.9.1","v0.10.0").unwrap().newer);
        assert!(compare("0.9.1","v1.0.0").unwrap().newer);
        assert!(!compare("0.9.1","v0.9.1").unwrap().newer);
        assert!(!compare("0.9.1","v0.9.0").unwrap().newer);
        assert_eq!(compare("0.9.1","v0.10.0").unwrap().latest,"0.10.0");
    }
    #[test]
    fn stable_release_transition_from_0_9_2(){
        assert!(compare("0.9.2","v1.0.0").unwrap().newer);
        assert!(!compare("1.0.0","v1.0.0").unwrap().newer);
        assert!(!compare("1.0.0","v0.9.2").unwrap().newer);
        assert!(compare("1.0.0","v1.0.1").unwrap().newer);
    }
    #[test]
    fn private_or_no_stable_release_is_not_a_network_failure() {
        assert_eq!(outcome("0.9.1",Some(404),""),Ok(UpdateOutcome::NoPublicStableRelease));
        assert_eq!(outcome("0.9.1",Some(0),"v1.0.0"),Ok(UpdateOutcome::Published(VersionCheck{latest:"1.0.0".into(),newer:true})));
        assert!(matches!(outcome("0.9.1",Some(0),"v0.9.0"),Ok(UpdateOutcome::Published(VersionCheck{newer:false,..}))));
        assert!(outcome("0.9.1",Some(0),"").is_err());
    }
    #[test]
    fn classifies_http_errors_and_transport_separately() {
        for (code,expected) in [(401,"HTTP 401"),(403,"HTTP 403"),(429,"HTTP 429"),(503,"HTTP 503"),(302,"HTTP 302")]{
            assert!(outcome("0.9.1",Some(code),"").unwrap_err().contains(expected));
        }
        assert!(outcome("0.9.1",Some(2),"").unwrap_err().contains("conexión"));
        assert!(outcome("0.9.1",Some(3),"").unwrap_err().contains("no reconocida"));
        assert!(outcome("0.9.1",None,"").is_err());
    }
    #[test]
    fn rejects_unrecognized_or_prerelease_tags() {
        for tag in ["","v1.0","v1.0.0-preview","v01.0.0","v1.0.0.0","v1.0.4294967296","https://example.com"] {
            assert!(compare("0.9.1",tag).is_err());
        }
        assert!(compare("invalid","v1.0.0").is_err());
    }
}
