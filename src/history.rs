//! Local, bounded telemetry for completed validated sessions. No game data,
//! process addresses, reward totals, or authorization are stored here.
use crate::settings;
use std::{fs, io::{self, Read}, path::Path, time::{Instant, SystemTime, UNIX_EPOCH}};

pub const MAX_RECORDS: usize = 200;
const MAX_FILE_BYTES: u64 = 64 * 1024;
const MAX_TIMESTAMP: u64 = 253_402_300_799; // 9999-12-31 UTC
const HEADER: &str = "resonance-history-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndReason { Disconnect, GameClosed, Error, TrainerClosed }

impl EndReason {
    fn code(self) -> &'static str {
        match self {
            Self::Disconnect => "disconnect", Self::GameClosed => "game-closed",
            Self::Error => "error", Self::TrainerClosed => "trainer-closed",
        }
    }
    fn parse(code: &str) -> Option<Self> {
        Some(match code {
            "disconnect" => Self::Disconnect, "game-closed" => Self::GameClosed,
            "error" => Self::Error, "trainer-closed" => Self::TrainerClosed,
            _ => return None,
        })
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Disconnect => "Desconexión manual",
            Self::GameClosed => "Juego cerrado",
            Self::Error => "Error de sesión",
            Self::TrainerClosed => "Trainer cerrado",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRecord {
    pub started: u64,
    pub seconds: u64,
    pub reason: EndReason,
    pub writes: u64,
    pub verified: [u64; 3],
    pub uncertain: bool,
}

pub struct SessionStart {
    timestamp: u64,
    instant: Instant,
}
impl SessionStart {
    pub fn now() -> Self {
        Self {
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().min(MAX_TIMESTAMP),
            instant: Instant::now(),
        }
    }
    pub fn finish(self, reason: EndReason, writes: u64, verified: [u64; 3], uncertain: bool) -> SessionRecord {
        SessionRecord { started: self.timestamp, seconds: self.instant.elapsed().as_secs(), reason, writes, verified, uncertain }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    records: Vec<SessionRecord>,
}
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Totals {
    pub sessions: usize,
    pub seconds: u64,
    pub writes: u64,
    pub verified: [u64; 3],
    pub uncertain: usize,
}
impl History {
    pub fn records(&self) -> &[SessionRecord] { &self.records }
    pub fn add(&mut self, record: SessionRecord) {
        if self.records.len() >= MAX_RECORDS { self.records.remove(0); }
        self.records.push(record);
    }
    pub fn totals(&self) -> Totals {
        let mut total = Totals { sessions: self.records.len(), ..Default::default() };
        for r in &self.records {
            total.seconds = total.seconds.saturating_add(r.seconds);
            total.writes = total.writes.saturating_add(r.writes);
            for (dst, value) in total.verified.iter_mut().zip(r.verified) {
                *dst = dst.saturating_add(value);
            }
            total.uncertain += if r.uncertain { 1 } else { 0 };
        }
        total
    }
    fn encode(&self) -> String {
        let mut output = format!("{HEADER}\n");
        for r in &self.records {
            let [exp,gil,mrp] = r.verified;
            output.push_str(&format!("{}\t{}\t{}\t{}\t{exp}\t{gil}\t{mrp}\t{}\n",
                r.started, r.seconds, r.reason.code(), r.writes, u8::from(r.uncertain)));
        }
        output
    }
    fn parse(text: &str) -> Result<Self, String> {
        let invalid = || "Formato de historial desconocido.".to_owned();
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) { return Err(invalid()); }
        let mut history = Self::default();
        for row in lines {
            if history.records.len() >= MAX_RECORDS { return Err(invalid()); }
            let fields: Vec<_> = row.split('\t').collect();
            if fields.len() != 8 { return Err(invalid()); }
            let number = |i: usize| fields[i].parse::<u64>().map_err(|_| invalid());
            let started = number(0)?;
            if started > MAX_TIMESTAMP { return Err(invalid()); }
            let reason = EndReason::parse(fields[2]).ok_or_else(|| invalid())?;
            let uncertain = match fields[7] { "0" => false, "1" => true, _ => return Err(invalid()) };
            history.add(SessionRecord { started, seconds: number(1)?, reason, writes: number(3)?,
                verified: [number(4)?,number(5)?,number(6)?], uncertain });
        }
        Ok(history)
    }
    pub fn load() -> Result<Self, String> {
        let path = settings::app_dir().ok_or("No se encontró APPDATA")?.join("session-history.txt");
        Self::load_at(&path)
    }
    fn load_at(path: &Path) -> Result<Self, String> {
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("No se pudo leer el historial: {e}")),
        };
        let mut bytes = Vec::new();
        file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(|e| format!("No se pudo leer el historial: {e}"))?;
        if bytes.len() as u64 > MAX_FILE_BYTES { return Err("El historial supera el tamaño permitido.".into()); }
        Self::parse(std::str::from_utf8(&bytes).map_err(|_| "Formato de historial desconocido.")?)
    }
    pub fn save(&self) -> Result<(), String> {
        let path = settings::app_dir().ok_or("No se encontró APPDATA")?.join("session-history.txt");
        self.save_at(&path)
    }
    fn save_at(&self, path: &Path) -> Result<(), String> {
        settings::write_atomic(path, self.encode().as_bytes()).map_err(|e| format!("No se pudo guardar el historial: {e}"))
    }
}

pub fn duration_text(seconds: u64) -> String {
    format!("{}:{:02}:{:02}", seconds/3600, seconds/60%60, seconds%60)
}

// Format UTC without a new dependency, using a bounded Gregorian calculation.
pub fn utc_text(timestamp: u64) -> String {
    let stamp = timestamp.min(MAX_TIMESTAMP);
    let mut days = stamp / 86400;
    let leap = |y: u64| y%4==0 && (y%100!=0 || y%400==0);
    let mut year=1970u64;
    loop {
        let n=if leap(year){366}else{365};
        if days<n { break; }
        days-=n;
        year+=1;
    }
    let months=[31,if leap(year){29}else{28},31,30,31,30,31,31,30,31,30,31];
    let mut month=0;
    while days>=months[month] { days-=months[month]; month+=1; }
    format!("{year:04}-{:02}-{:02} {:02}:{:02}:{:02} UTC", month+1, days+1, stamp/3600%24, stamp/60%60, stamp%60)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(i:u64) -> SessionRecord {
        SessionRecord { started: i, seconds: 30, reason: EndReason::Disconnect, writes: 7, verified:[2,3,1], uncertain: i%2==0 }
    }
    #[test]
    fn record_roundtrip_retention_and_totals() {
        let mut h=History::default();
        for i in 0..=MAX_RECORDS as u64 { h.add(sample(i)); }
        assert_eq!(h.records().len(),MAX_RECORDS);
        assert_eq!(h.records()[0].started,1);
        assert_eq!(History::parse(&h.encode().replace('\n',"\r\n")).unwrap(),h);
        assert_eq!(h.totals(),Totals{sessions:200,seconds:6000,writes:1400,verified:[400,600,200],uncertain:100});
    }
    #[test]
    fn malformed_history_and_bounded_timestamps() {
        for row in ["1\t2\tbad\t3\t4\t5\t6\t0","1\t2\tdisconnect\t3\t4\t5\t6\t2","253402300800\t2\terror\t3\t4\t5\t6\t0","1\t2"] {
            assert!(History::parse(&format!("{HEADER}\n{row}\n")).is_err());
        }
        assert!(History::parse("bad header").is_err());
        let mut h=History::default(); h.add(sample(1));
        let row=h.encode().lines().nth(1).unwrap().to_owned();
        assert!(History::parse(&format!("{HEADER}\n{}",format!("{row}\n").repeat(MAX_RECORDS+1))).is_err());
    }
    #[test]
    fn utc_and_duration_formatting() {
        assert_eq!(utc_text(0),"1970-01-01 00:00:00 UTC");
        assert_eq!(utc_text(951782400),"2000-02-29 00:00:00 UTC");
        assert_eq!(utc_text(MAX_TIMESTAMP),"9999-12-31 23:59:59 UTC");
        assert_eq!(duration_text(3661),"1:01:01");
    }
    #[test]
    fn session_start_records_final_counters() {
        let start=SessionStart::now();
        let record=start.finish(EndReason::TrainerClosed,12,[3,4,5],true);
        assert_eq!(record.reason,EndReason::TrainerClosed);
        assert_eq!(record.writes,12);
        assert_eq!(record.verified,[3,4,5]);
        assert!(record.uncertain);
    }
    #[test]
    fn history_persistence_and_corruption() {
        let nonce=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir=std::env::temp_dir().join(format!("resonance-history-test-{}-{nonce}",std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path=dir.join("session-history.txt");
        assert_eq!(History::load_at(&path).unwrap(),History::default());
        let mut h=History::default(); h.add(sample(2)); h.save_at(&path).unwrap();
        assert_eq!(History::load_at(&path).unwrap(),h);
        h.add(sample(3)); h.save_at(&path).unwrap();
        assert_eq!(History::load_at(&path).unwrap(),h);
        fs::write(&path,"invalid").unwrap();
        assert!(History::load_at(&path).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(),"invalid");
        fs::remove_dir_all(dir).unwrap();
    }
}
