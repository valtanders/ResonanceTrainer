use std::collections::BTreeSet;

pub type Pattern = Vec<Option<u8>>;

pub fn parse(s: &str) -> Result<Pattern, String> {
    s.split_whitespace().map(|part| {
        if part == "??" { Ok(None) }
        else { u8::from_str_radix(part, 16).map(Some).map_err(|_| format!("Patrón inválido: {part}")) }
    }).collect()
}

pub fn matches(bytes: &[u8], pat: &[Option<u8>]) -> bool {
    bytes.len() >= pat.len() && bytes.iter().zip(pat).all(|(&x, &p)| p.map_or(true, |v| x == v))
}

fn u16_at(b: &[u8], p: usize) -> Option<u16> { Some(u16::from_le_bytes(b.get(p..p.checked_add(2)?)?.try_into().ok()?)) }
fn u32_at(b: &[u8], p: usize) -> Option<u32> { Some(u32::from_le_bytes(b.get(p..p.checked_add(4)?)?.try_into().ok()?)) }

#[derive(Clone, Debug)]
pub struct Section { pub rva: usize, pub raw: usize, pub size: usize, pub virtual_size: usize, pub flags: u32 }

pub struct Pe<'a> { pub bytes: &'a [u8], pub sections: Vec<Section>, pub image_size: usize }

impl<'a> Pe<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, String> {
        let parse = || -> Option<Self> {
            if bytes.get(..2)? != b"MZ" { return None; }
            let p = u32_at(bytes, 0x3c)? as usize;
            if bytes.get(p..p.checked_add(4)?)? != b"PE\0\0" { return None; }
            if u16_at(bytes, p+4)? != 0x8664 { return None; }
            let n = u16_at(bytes, p+6)? as usize;
            let optional = u16_at(bytes, p+20)? as usize;
            if n == 0 || n > 96 || optional < 64 || u16_at(bytes, p+24)? != 0x20b { return None; }
            let image_size = u32_at(bytes, p+24+56)? as usize;
            let mut sections = Vec::new();
            let start = p+24+optional;
            for i in 0..n {
                let q = start + i*40;
                let virtual_size = u32_at(bytes,q+8)? as usize;
                let rva = u32_at(bytes,q+12)? as usize;
                let size = u32_at(bytes,q+16)? as usize;
                let raw = u32_at(bytes,q+20)? as usize;
                let flags = u32_at(bytes,q+36)?;
                if size != 0 && raw.checked_add(size)? > bytes.len() { return None; }
                if rva >= image_size { return None; }
                sections.push(Section{rva, raw, size, virtual_size, flags});
            }
            Some(Self{bytes, sections, image_size})
        };
        parse().ok_or_else(|| "Ejecutable PE x64 inválido".to_owned())
    }
    pub fn is_data(&self, rva: usize, size: usize) -> bool {
        self.sections.iter().any(|s| {
            let end = s.rva.saturating_add(s.virtual_size.max(s.size)).min(self.image_size);
            s.flags & 0x2000_0000 == 0 && s.flags & 0x8000_0000 != 0 &&
                rva >= s.rva && rva.checked_add(size).is_some_and(|n| n <= end)
        })
    }
    // Busca sólo instrucciones en secciones ejecutables; resuelve desplazamiento
    // RIP firmado usando el RVA de la instrucción, no su offset en el archivo.
    pub fn rip_targets(&self, spec: (&str, usize, usize)) -> Result<Vec<(usize, usize)>, String> {
        let (p, disp, instr_len) = spec; let pattern = parse(p)?;
        let anchor = pattern.iter().enumerate().find_map(|(i,x)| x.map(|v|(i,v))).ok_or("Patrón vacío")?;
        if disp+4 > pattern.len() { return Err("Desplazamiento inválido".into()); }
        let mut results = BTreeSet::new();
        for s in self.sections.iter().filter(|s| s.flags & 0x2000_0000 != 0 && s.size >= pattern.len()) {
            let b = &self.bytes[s.raw..s.raw+s.size];
            for (a, &value) in b.iter().enumerate() {
                if value != anchor.1 || a < anchor.0 { continue; }
                let i = a - anchor.0;
                if i + pattern.len() > b.len() || !matches(&b[i..], &pattern) { continue; }
                let d = i32::from_le_bytes(b[i+disp..i+disp+4].try_into().unwrap()) as i64;
                let hit = s.rva + i;
                let target = hit as i64 + instr_len as i64 + d;
                if target > 0 && (target as usize) < self.image_size {
                    results.insert((hit, target as usize));
                }
            }
        }
        Ok(results.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn wildcard() {
        let p=parse("48 8D ?? 01").unwrap();
        assert!(matches(&[0x48,0x8d,0xee,1,2],&p));
        assert!(!matches(&[0x48,0x8d,0xee,2],&p));
        assert!(!matches(&[0x48],&p));
    }
    #[test] fn signed_rip_target() {
        let mut b=vec![0u8;64];
        b[0..7].copy_from_slice(&[0x48,0x8d,0x0d,0xf1,0xff,0xff,0xff]);
        let pe=Pe{bytes:&b,sections:vec![Section{rva:0x1000,raw:0,size:b.len(),virtual_size:b.len(),flags:0x2000_0000}],image_size:0x4000};
        assert_eq!(pe.rip_targets(("48 8D 0D ?? ?? ?? ??",3,7)).unwrap(),vec![(0x1000,0xff8)]);
    }
}
