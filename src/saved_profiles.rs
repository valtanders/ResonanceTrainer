//! Named reward selections. No engine commands, consent, or active state.
use crate::settings::{self, Selection};
use std::{fs, io, path::{Path, PathBuf}};

pub const MAX_PROFILES: usize = 32;
pub const MAX_NAME_CHARS: usize = 32;
const MAX_FILE_BYTES: u64 = 16 * 1024;
const HEADER: &str = "resonance-profiles-v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedProfile {
    pub name: String,
    pub selection: [Selection; 3],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProfileBook {
    entries: Vec<SavedProfile>,
}

impl ProfileBook {
    pub fn entries(&self) -> &[SavedProfile] { &self.entries }

    fn make_profile(&self, name: &str, selection: [Selection; 3], except: Option<usize>) -> Result<SavedProfile, String> {
        // Reject separators even if they would disappear after trimming.
        if name.chars().any(char::is_control) {
            return Err("El nombre del perfil contiene caracteres de control.".into());
        }
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return Err("El nombre del perfil debe tener entre 1 y 32 caracteres.".into());
        }
        let folded = name.to_lowercase();
        if self.entries.iter().enumerate().any(|(i, p)| Some(i) != except && p.name.to_lowercase() == folded) {
            return Err("Ya existe un perfil con ese nombre.".into());
        }
        if selection.iter().any(|s| !(1..=100).contains(&s.value)) {
            return Err("Multiplicadores fuera del rango 1–100.".into());
        }
        Ok(SavedProfile { name: name.to_owned(), selection })
    }

    pub fn add(&mut self, name: &str, selection: [Selection; 3]) -> Result<usize, String> {
        if self.entries.len() >= MAX_PROFILES {
            return Err("Se alcanzó el límite de 32 perfiles.".into());
        }
        let entry = self.make_profile(name, selection, None)?;
        self.entries.push(entry);
        Ok(self.entries.len() - 1)
    }

    fn replace(&mut self, index: usize, name: &str, selection: [Selection; 3]) -> Result<(), String> {
        if index >= self.entries.len() { return Err("Perfil no encontrado.".into()); }
        let entry = self.make_profile(name, selection, Some(index))?;
        self.entries[index] = entry;
        Ok(())
    }

    pub fn rename(&mut self, index: usize, name: &str) -> Result<(), String> {
        let selection = self.entries.get(index).ok_or("Perfil no encontrado.")?.selection;
        self.replace(index, name, selection)
    }

    pub fn update_values(&mut self, index: usize, selection: [Selection; 3]) -> Result<(), String> {
        let name = self.entries.get(index).ok_or("Perfil no encontrado.")?.name.clone();
        self.replace(index, &name, selection)
    }

    pub fn remove(&mut self, index: usize) -> Result<(), String> {
        if index >= self.entries.len() { return Err("Perfil no encontrado.".into()); }
        self.entries.remove(index);
        Ok(())
    }

    // Only copies selections. In particular, a disabled channel retains its
    // chosen value but still yields an effective multiplier of one.
    pub fn select(&self, index: usize, prefs: &mut settings::Preferences) -> Result<(), String> {
        prefs.selection = self.entries.get(index).ok_or("Perfil no encontrado.")?.selection;
        Ok(())
    }

    fn encode(&self) -> String {
        let mut out = format!("{HEADER}\n");
        for item in &self.entries {
            out.push_str(&item.name);
            for s in item.selection {
                out.push_str(&format!("\t{}:{}", s.value, u8::from(s.enabled)));
            }
            out.push('\n');
        }
        out
    }

    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text.lines();
        if lines.next() != Some(HEADER) {
            return Err("Formato de perfiles desconocido.".into());
        }
        let mut book = Self::default();
        for line in lines {
            let mut parts = line.split('\t');
            let name = parts.next().ok_or("Formato de perfiles desconocido.")?;
            let mut selection = [Selection::new(1, false); 3];
            for s in &mut selection {
                let (value, enabled) = parts.next().and_then(|p| p.split_once(':'))
                    .ok_or("Formato de perfiles desconocido.")?;
                let value = value.parse::<u32>().map_err(|_| "Formato de perfiles desconocido.")?;
                let enabled = match enabled {
                    "0" => false, "1" => true, _ => return Err("Formato de perfiles desconocido.".into()),
                };
                if !(1..=100).contains(&value) {
                    return Err("Multiplicadores fuera del rango 1–100.".into());
                }
                *s = Selection::new(value, enabled);
            }
            if parts.next().is_some() { return Err("Formato de perfiles desconocido.".into()); }
            book.add(name, selection)?;
        }
        Ok(book)
    }

    pub fn load() -> Result<Self, String> { Self::load_at(&path()?) }

    fn load_at(path: &Path) -> Result<Self, String> {
        Self::read_at(path, true)
    }

    fn read_at(path: &Path, allow_missing: bool) -> Result<Self, String> {
        // A missing file is an empty collection. A malformed or unreadable one
        // must NOT be overwritten by an empty collection.
        use std::io::Read;
        let file = match fs::File::open(path) {
            Ok(file) => file,
            Err(e) if allow_missing && e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("No se pudieron leer los perfiles: {e}")),
        };
        let mut bytes = Vec::new();
        file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)
            .map_err(|e| format!("No se pudieron leer los perfiles: {e}"))?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err("El archivo de perfiles supera el tamaño permitido.".into());
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| "Formato de perfiles desconocido.")?;
        Self::parse(text)
    }

    // Import validates the whole file. Identical names/values are skipped;
    // any differing name collision or capacity error rejects the entire merge.
    pub fn import_from(&self, path: &Path) -> Result<(Self, usize), String> {
        let incoming = Self::read_at(path, false)?;
        self.merge(&incoming)
    }

    fn merge(&self, incoming: &Self) -> Result<(Self, usize), String> {
        let mut candidate = self.clone();
        let mut added = 0;
        for entry in incoming.entries() {
            let folded = entry.name.to_lowercase();
            if let Some(existing) = candidate.entries.iter().find(|p| p.name.to_lowercase() == folded) {
                if existing.selection != entry.selection {
                    return Err(format!("Conflicto al importar el perfil: {}", entry.name));
                }
                continue;
            }
            candidate.add(&entry.name, entry.selection)?;
            added += 1;
        }
        Ok((candidate, added))
    }

    pub fn export_to(&self, path: &Path) -> Result<(), String> {
        use std::io::Write;
        // Explicitly requested, new file only. Never overwrite arbitrary files.
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)
            .map_err(|e| format!("No se pudieron exportar los perfiles: {e}"))?;
        let result = file.write_all(self.encode().as_bytes()).and_then(|()| file.sync_all());
        drop(file);
        if let Err(e) = result {
            let _ = fs::remove_file(path);
            return Err(format!("No se pudieron exportar los perfiles: {e}"));
        }
        Ok(())
    }

    pub fn save(&self) -> Result<(), String> { self.save_at(&path()?) }

    fn save_at(&self, path: &Path) -> Result<(), String> {
        settings::write_atomic(path, self.encode().as_bytes())
            .map_err(|e| format!("No se pudieron guardar los perfiles: {e}"))
    }
}

fn path() -> Result<PathBuf, String> {
    settings::app_dir().map(|p| p.join("profiles.txt")).ok_or_else(||"No se encontró APPDATA".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rewards::Multipliers, settings::Preferences};
    fn sample() -> [Selection; 3] {
        [Selection::new(5, true), Selection::new(25, false), Selection::new(2, true)]
    }
    #[test]
    fn named_profiles_roundtrip_and_selection_only() {
        let mut book = ProfileBook::default();
        let i = book.add("  Exploración  ", sample()).unwrap();
        assert_eq!(book.entries()[i].name, "Exploración");
        let restored = ProfileBook::parse(&book.encode().replace('\n', "\r\n")).unwrap();
        assert_eq!(restored, book);
        let mut prefs = Preferences::default();
        prefs.compact = true;
        prefs.hotkeys.enabled = true;
        let before = prefs;
        restored.select(i, &mut prefs).unwrap();
        assert_eq!(prefs.multipliers(), Multipliers { exp: 5, gil: 1, mrp: 2 });
        assert_eq!(prefs.selection[1].value, 25);
        prefs.selection = before.selection;
        assert_eq!(prefs, before);
        assert!(restored.select(99, &mut prefs).is_err());
        assert_eq!(prefs, before);
        let shared = crate::hotkey_state::new_shared(prefs);
        let mut state = crate::hotkey_state::lock(&shared);
        restored.select(i, &mut state.preferences).unwrap();
        assert!(state.apply_selection(std::time::Instant::now()).is_none());
    }
    #[test]
    fn validates_names_bounds_and_capacity() {
        let mut book = ProfileBook::default();
        assert!(book.add("", sample()).is_err());
        assert!(book.add("x\ty", sample()).is_err());
        assert!(book.add(&"a".repeat(33), sample()).is_err());
        let mut bad = sample();
        bad[0].value = 101;
        assert!(book.add("invalid", bad).is_err());
        book.add("Exploración", sample()).unwrap();
        assert!(book.add(" EXPLORACIÓN ", sample()).is_err());
        for i in 1..MAX_PROFILES { book.add(&format!("Perfil {i}"), sample()).unwrap(); }
        assert!(book.add("Extra", sample()).is_err());
    }
    #[test]
    fn replace_and_remove_preserve_other_profiles() {
        let mut book = ProfileBook::default();
        book.add("A", sample()).unwrap();
        book.add("B", sample()).unwrap();
        assert!(book.rename(0, "B").is_err());
        assert_eq!(book.entries()[0].name, "A");
        book.rename(0, "a").unwrap();
        assert_eq!(book.entries()[0].selection, sample());
        book.update_values(0, [Selection::new(10,true);3]).unwrap();
        assert_eq!(book.entries()[0].name, "a");
        assert_eq!(book.entries()[0].selection[0].value,10);
        book.remove(0).unwrap();
        assert_eq!(book.entries()[0].name,"B");
        assert!(book.remove(5).is_err());
    }
    #[test]
    fn malformed_files_are_rejected_not_clamped() {
        for row in ["A\t0:1\t2:1\t3:0", "A\t101:1\t2:1\t3:0", "A\t1:2\t2:1\t3:0", "A\t1:1\t2:0", "A\t1:1\t2:1\t3:0\textra"] {
            assert!(ProfileBook::parse(&format!("{HEADER}\n{row}\n")).is_err());
        }
        assert!(ProfileBook::parse("invalid").is_err());
        assert_eq!(ProfileBook::parse(&format!("{HEADER}\n")).unwrap(), ProfileBook::default());
    }
    #[test]
    fn file_roundtrip_and_invalid_file_not_modified() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("resonance-profiles-test-{}-{nonce}", std::process::id()));
        let path = dir.join("profiles.txt");
        // Unique for this test process; don't touch a real user's APPDATA.
        fs::create_dir(&dir).unwrap();
        let mut book = ProfileBook::default();
        book.add("A", sample()).unwrap();
        book.save_at(&path).unwrap();
        assert_eq!(ProfileBook::load_at(&path).unwrap(), book);
        book.remove(0).unwrap();
        book.save_at(&path).unwrap();
        assert_eq!(ProfileBook::load_at(&path).unwrap(), book);
        fs::write(&path, b"invalid data").unwrap();
        assert!(ProfileBook::load_at(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"invalid data");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn import_merges_identical_skips_and_conflicts_atomically() {
        let mut local=ProfileBook::default();
        local.add("Original",sample()).unwrap();
        let mut incoming=ProfileBook::default();
        incoming.add("ORIGINAL",sample()).unwrap();
        incoming.add("Nuevo",[Selection::new(3,true);3]).unwrap();
        let (merged,added)=local.merge(&incoming).unwrap();
        assert_eq!(added,1);
        assert_eq!(merged.entries()[0].name,"Original");
        assert_eq!(merged.entries()[1].name,"Nuevo");
        incoming.update_values(0,[Selection::new(10,true);3]).unwrap();
        assert!(local.merge(&incoming).is_err());
        assert_eq!(local.entries().len(),1);
        assert_eq!(local.entries()[0].selection,sample());
        for i in 1..MAX_PROFILES { local.add(&format!("Profile {i}"), sample()).unwrap(); }
        let mut only_new=ProfileBook::default(); only_new.add("Extra",sample()).unwrap();
        assert!(local.merge(&only_new).is_err());
    }

    #[test]
    fn export_no_overwrite_and_import_requires_valid_existing_file() {
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir=std::env::temp_dir().join(format!("resonance-transfer-test-{}-{nonce}",std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path=dir.join("export.txt");
        let local=ProfileBook::default();
        assert!(local.import_from(&path).is_err());
        let mut book=ProfileBook::default();
        book.add("Árbol",sample()).unwrap();
        book.export_to(&path).unwrap();
        assert_eq!(local.import_from(&path).unwrap(),(book.clone(),1));
        let original=fs::read(&path).unwrap();
        assert!(local.export_to(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(),original);
        fs::write(&path,b"invalid").unwrap();
        assert!(local.import_from(&path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
