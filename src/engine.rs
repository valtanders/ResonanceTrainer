use std::{collections::{HashMap,HashSet}, fs};
use sha2::{Digest,Sha256};
use crate::{pattern::{self,Pe}, profile::*, rewards::{Multipliers,OwnedInt,valid_rate,scale_rate,ready_multipliers,can_reacquire_read_only}, windows::{Process,pointer,get_u32,get_ptr}};

#[derive(Clone,Copy,Debug,Eq,PartialEq,Hash)]
struct Object { index:usize, ptr:usize, serial:u32, slot:usize }
#[derive(Clone,Copy,Debug)]
struct Unit { id:Object, exp:OwnedInt, gil:OwnedInt }
#[derive(Clone,Copy,Debug)]
struct Rate { row:usize, original:f32, last:f32 }

#[derive(Default,Clone,Debug)]
pub struct Report {
    pub connected:bool, pub pid:u32, pub base:usize,
    pub class_found:bool, pub class_resets:u64, pub enemies:usize, pub examples:Vec<(i32,i32)>, pub exp_ready:bool, pub gil_ready:bool,
    pub rate:Option<f32>, pub rate_supported:bool, pub active:Multipliers, pub requested:Multipliers,
    pub message:String, pub writes:u64, pub verified_writes:[u64;3], pub restoration_uncertain:bool,
}
pub struct Engine {
    process:Process, name_pool:usize, obj_array:usize, diff_slot:Option<usize>,
    class:Option<Object>, checked:HashSet<Object>, blocked:HashSet<Object>, units:HashMap<Object,Unit>,
    rate:Option<Rate>, rate_lock:bool, active:Multipliers, requested:Multipliers, writes:u64, verified_writes:[u64;3],
    warnings:Vec<String>, uncertain:bool, report:Report,
}
fn read_name(p:&Process,pool:usize,idx:u32)->Option<String>{
    let block=(idx>>16) as usize;
    let off=(idx&0xffff) as usize*2;
    let bp=p.ptr(pool.checked_add(0x10+block*8)?).ok()?;
    if !pointer(bp){return None;}
    let at=bp.checked_add(off)?;
    let header=p.u16(at).ok()?;
    let len=(header>>6) as usize;
    if len==0 || len>120 {return None;}
    if header&1==0{
        let raw=p.bytes(at+2,len).ok()?;
        String::from_utf8(raw).ok()
    }else{
        let raw=p.bytes(at+2,len*2).ok()?;
        let words:Vec<_>=raw.chunks_exact(2).map(|x|u16::from_le_bytes([x[0],x[1]])).collect();
        String::from_utf16(&words).ok()
    }
}
fn valid_array(p:&Process,a:usize)->bool {
    let Ok(chunks)=p.ptr(a) else{return false;};
    let Ok(n)=p.u32(a+0x14) else{return false;};
    pointer(chunks) && (2000..=4_000_000).contains(&n) && p.ptr(chunks).is_ok_and(pointer)
}
fn live_candidates(p:&Process,pe:&Pe,spec:(&str,usize,usize))->Result<Vec<usize>,String>{
    let pat=pattern::parse(spec.0)?;
    let mut out=Vec::new();
    for (hit,rva) in pe.rip_targets(spec)? {
        if !pe.is_data(rva,8){continue;}
        let at=p.base+hit;
        if p.bytes(at,pat.len()).is_ok_and(|b|pattern::matches(&b,&pat)){
            // Vuelve a calcular el RIP desde los bytes realmente cargados.
            let disp=p.u32(at+spec.1)? as i32 as i64;
            let actual=at as i64+spec.2 as i64+disp;
            if actual == (p.base+rva) as i64 { out.push(p.base+rva); }
        }
    }
    out.sort_unstable();out.dedup();Ok(out)
}
fn unique(mut v:Vec<usize>,label:&str)->Result<usize,String>{
    v.sort_unstable();v.dedup();
    if v.len()==1 {Ok(v[0])}else{Err(format!("{label}: {} candidatos válidos; se requiere uno.",v.len()))}
}

impl Engine {
    pub fn connect()->Result<Self,String>{
        let process=Process::find()?;
        let file=fs::read(&process.path).map_err(|e|format!("No se pudo leer el ejecutable: {e}"))?;
        let digest=format!("{:x}",Sha256::digest(&file));
        if digest!=SHA256{return Err(format!("SHA-256 diferente de la build {BUILD}. Bloqueado. Detectado: {digest}"));}
        let pe=Pe::parse(&file)?;
        if pe.image_size!=process.size{return Err("El tamaño del módulo cargado no coincide con el ejecutable.".into());}
        for &(rva,s) in BUILD_CHECKS{
            let pat=pattern::parse(s)?;
            if rva+pat.len()>process.size || !pattern::matches(&process.bytes(process.base+rva,pat.len())?,&pat){
                return Err(format!("Firma de build inválida en RVA 0x{rva:X}. Cerrá otros trainers o mods que parcheen código."));
            }
        }
        let hint_pool=process.base+NAME_POOL_HINT;
        let mut pools=Vec::new();
        if pe.is_data(NAME_POOL_HINT,0x18) && read_name(&process,hint_pool,0).as_deref()==Some("None"){pools.push(hint_pool);}
        for &spec in NAME_PATTERNS{
            pools.extend(live_candidates(&process,&pe,spec)?.into_iter().filter(|&x| read_name(&process,x,0).as_deref()==Some("None")));
        }
        let name_pool=unique(pools,"FNamePool")?;
        let mut arrays=live_candidates(&process,&pe,ARRAY_PATTERN)?.into_iter().filter(|&x|valid_array(&process,x)).collect::<Vec<_>>();
        let hint_array=process.base+OBJECT_ARRAY_HINT;
        if pe.is_data(OBJECT_ARRAY_HINT,0x18) && valid_array(&process,hint_array){arrays.push(hint_array);}
        let obj_array=unique(arrays,"GUObjectArray")?;
        let diff=live_candidates(&process,&pe,DIFFICULTY_PATTERN)?;
        let diff_slot=if diff.len()==1 {Some(diff[0])}else{None};
        let report=Report{connected:true,pid:process.pid,base:process.base,rate_supported:diff_slot.is_some(),message:"Build verificada. Buscando unidades…".into(),..Default::default()};
        Ok(Self{process,name_pool,obj_array,diff_slot,class:None,checked:HashSet::new(),blocked:HashSet::new(),units:HashMap::new(),rate:None,rate_lock:false,active:Multipliers::default(),requested:Multipliers::default(),writes:0,verified_writes:[0;3],warnings:vec![],uncertain:false,report})
    }
    pub fn alive(&self)->bool {self.process.alive()}
    fn objects(&self)->Result<Vec<Object>,String>{
        let p=&self.process;
        let chunks=p.ptr(self.obj_array)?;
        let count=p.u32(self.obj_array+0x14)? as usize;
        if !pointer(chunks) || !(2000..=4_000_000).contains(&count){return Err("Array UE inválido".into());}
        let mut result=Vec::with_capacity(count.min(300_000));
        for chunk_index in 0..count.div_ceil(OBJECTS_PER_CHUNK) {
            let chunk=p.ptr(chunks+chunk_index*8)?;
            if !pointer(chunk){return Err("Chunk UE inválido".into());}
            let n=(count-chunk_index*OBJECTS_PER_CHUNK).min(OBJECTS_PER_CHUNK);
            let bytes=p.bytes(chunk,n*OBJECT_ITEM)?;
            for (index, item) in bytes.chunks_exact(OBJECT_ITEM).enumerate(){
                let ptr=get_ptr(item,0);
                if pointer(ptr){result.push(Object{index:chunk_index*OBJECTS_PER_CHUNK+index,ptr,serial:get_u32(item,16),slot:chunk+index*OBJECT_ITEM});}
            }
        }
        if p.ptr(self.obj_array)?!=chunks {return Err("El array cambió durante la lectura".into());}
        Ok(result)
    }
    fn header(&self,id:Object)->Option<[u8;32]>{
        let p=&self.process;
        let mut item=[0;OBJECT_ITEM];
        p.read(id.slot,&mut item).ok()?;
        if get_ptr(&item,0)!=id.ptr || get_u32(&item,16)!=id.serial{return None;}
        let mut b=[0;32];
        p.read(id.ptr,&mut b).ok()?;
        if get_u32(&b,12) as usize!=id.index || get_u32(&b,8)&0x18000!=0 {return None;}
        Some(b)
    }
    fn is_enemy(&self,id:Object)->bool{
        let Some(class)=self.class else{return false;};
        // Verifica que el slot todavía pertenece al chunk activo en UE.
        let p=&self.process;
        let Ok(count)=p.u32(self.obj_array+0x14) else{return false;};
        if id.index >= count as usize{return false;}
        let Ok(chunks)=p.ptr(self.obj_array) else{return false;};
        if !pointer(chunks){return false;}
        let Ok(chunk)=p.ptr(chunks+(id.index/OBJECTS_PER_CHUNK)*8) else{return false;};
        if !pointer(chunk)||chunk+(id.index%OBJECTS_PER_CHUNK)*OBJECT_ITEM!=id.slot{return false;}
        let Some(h)=self.header(id) else{return false;};
        if get_ptr(&h,16)!=class.ptr{return false;}
        let Some(name)=read_name(&self.process,self.name_pool,get_u32(&h,24)) else{return false;};
        if name.starts_with("Default__") {return false;}
        let mut rel=[0];
        self.process.read(id.ptr+RELATION_OFFSET,&mut rel).is_ok() && rel[0]==2
    }
    fn acquire_class(&self,objects:&[Object])->Option<Object>{
        for &id in objects {
            let Some(h)=self.header(id) else{continue;};
            if read_name(&self.process,self.name_pool,get_u32(&h,24)).as_deref()!=Some("CPP_BtlUnitParameter"){continue;}
            let class=get_ptr(&h,16);
            if pointer(class) && self.process.u32(class+0x18).ok().and_then(|n|read_name(&self.process,self.name_pool,n)).as_deref()==Some("Class"){
                return Some(id);
            }
        }
        None
    }
    fn scan_units(&mut self)->Result<(),String>{
        let objects=self.objects()?;
        if self.class.is_some_and(|id|self.header(id).is_none()){
            // Durante una transición de mapa, una sesión que jamás escribió
            // y no tiene solicitudes puede descartar su caché sólo de lectura.
            // Si pudo haber modificado datos, se conserva el bloqueo original.
            if !can_reacquire_read_only(self.writes,self.requested,self.active,self.uncertain){
                return Err("Cambió la clase de unidades. Detené el trainer y reiniciá el juego.".into());
            }
            self.class=None;
            self.checked.clear();
            self.blocked.clear();
            self.units.clear();
            self.report.class_resets+=1;
        }
        if self.class.is_none(){
            self.class=self.acquire_class(&objects);
            if self.class.is_none(){return Ok(());}
        }
        // Los objetos desaparecidos jamás se restauran escribiendo punteros viejos.
        let ids:HashSet<_>=objects.iter().copied().collect();
        self.checked.retain(|id|ids.contains(id));
        self.blocked.retain(|id|ids.contains(id));
        let altered:HashSet<_>=self.units.iter().filter(|(id,u)|!ids.contains(*id)&&(u.exp.last!=u.exp.original||u.gil.last!=u.gil.original)).map(|(id,_)|(id.index,id.ptr)).collect();
        self.units.retain(|id,_|ids.contains(id));
        // Una identidad reasignada en la misma dirección puede conservar el
        // valor multiplicado: se excluye para impedir multiplicaciones dobles.
        for id in objects{
            if altered.contains(&(id.index,id.ptr)){
                self.blocked.insert(id);self.uncertain=true;
                self.warn("La identidad de una unidad modificada cambió; no se reutiliza su valor como base.".into());
            }
            if self.checked.contains(&id)||self.blocked.contains(&id){continue;}
            self.checked.insert(id);
            let Some(h)=self.header(id) else {self.checked.remove(&id);continue;};
            if get_ptr(&h,16)!=self.class.unwrap().ptr {continue;}
            if !self.is_enemy(id){ self.checked.remove(&id);continue; }
            let (Ok(exp),Ok(gil))=(self.process.u32(id.ptr+EXP_OFFSET),self.process.u32(id.ptr+GIL_OFFSET)) else {self.checked.remove(&id);continue;};
            let (exp,gil)=(exp as i32,gil as i32);
            if !(0..=MAX_REWARD).contains(&exp)||!(0..=MAX_REWARD).contains(&gil){self.checked.remove(&id);continue;}
            self.units.insert(id,Unit{id,exp:OwnedInt::new(exp),gil:OwnedInt::new(gil)});
        }
        Ok(())
    }
    fn warn(&mut self,s:String){if !self.warnings.contains(&s){self.warnings.push(s);} if self.warnings.len()>12{self.warnings.remove(0);}}
    pub fn set(&mut self,m:Multipliers)->Result<(),String>{
        if !m.valid(){return Err("Multiplicadores fuera del rango 1–100.".into());}
        self.requested=m;
        // Sólo se encola MRP si hay una firma de destino válida. Un fallo
        // definitivo en MRP no bloquea los dos canales de recompensas.
        if self.requested.mrp>1 && (self.diff_slot.is_none() || self.rate_lock){
            self.requested.mrp=1;
            self.warn("MRP bloqueado: firma no válida o fila de dificultad invalidada. EXP y Gil son independientes.".into());
        }
        self.refresh_report();
        self.resolve_requested();
        self.apply();
        self.refresh_report();
        Ok(())
    }
    fn resolve_requested(&mut self){
        if self.rate_lock {self.requested.mrp=1;}
        self.active=ready_multipliers(
            self.requested,self.active,self.report.exp_ready,self.report.gil_ready,
            self.report.rate_supported&&self.report.rate.is_some()
        );
        if self.rate_lock {self.active.mrp=1;}
    }
    fn update_int(p:&Process,addr:usize,field:&mut OwnedInt,m:u32)->Result<bool,String>{
        let cur=p.u32(addr)? as i32;
        // Actualiza la base de un campo que aún no se ha modificado (por
        // ejemplo si la unidad se estaba inicializando).
        if field.last==field.original && !field.conflict && (0..=MAX_REWARD).contains(&cur){
            field.original=cur;field.last=cur;
        }
        // No escribir campos inactivos que nunca se multiplicaron.
        if m==1 && field.last==field.original {return Ok(false);}
        let Some(target)=field.target(cur,m)? else{field.last=cur;return Ok(false);};
        p.write4(addr,target.to_le_bytes())?;
        field.last=target;
        if p.u32(addr)? as i32!=target {field.conflict=true;return Err("No se pudo verificar la escritura".into());}
        Ok(true)
    }
    fn apply_units(&mut self){
        let m=self.active;
        let keys:Vec<_>=self.units.keys().copied().collect();
        for id in keys{
            if !self.is_enemy(id){continue;}
            let Some(unit)=self.units.get_mut(&id) else{continue;};
            let exp=Self::update_int(&self.process,id.ptr+EXP_OFFSET,&mut unit.exp,m.exp);
            let gil=if self.is_enemy(id){
                let unit=self.units.get_mut(&id).unwrap();
                Self::update_int(&self.process,id.ptr+GIL_OFFSET,&mut unit.gil,m.gil)
            }else{Ok(false)};
            for (channel,(label,r)) in [("EXP",exp),("Gil",gil)].into_iter().enumerate(){
                match r{Ok(true)=>{self.writes+=1;self.verified_writes[channel]+=1;},Ok(false)=>{},Err(e)=>{
                    if e=="Campo en conflicto"{continue;}
                    self.uncertain=true;self.warn(format!("{label}: {e}"));
                }}
            }
        }
    }
    fn current_rate(&self)->Option<(usize,f32)>{
        let slot=self.diff_slot?;
        let row=self.process.ptr(slot).ok()?;
        if !pointer(row) || row%4!=0 {return None;}
        let v=f32::from_bits(self.process.u32(row+MRP_OFFSET).ok()?);
        (valid_rate(v) && self.process.ptr(slot).ok()==Some(row)).then_some((row,v))
    }
    fn update_rate(&mut self)->Result<(),String>{
        let current=self.current_rate();
        if let Some(old)=self.rate{
            // Nunca restaurar una fila vieja cuya validez ya no se puede probar.
            if current.map(|x|x.0)!=Some(old.row){
                self.rate=None;self.rate_lock=true;self.active.mrp=1;self.requested.mrp=1;self.uncertain=true;
                return Err("La fila de dificultad cambió. MRP desactivado. Reiniciá el juego para descartar la modificación anterior.".into());
            }
            let (_,cur)=current.unwrap();
            if cur.to_bits()!=old.last.to_bits() && cur.to_bits()!=old.original.to_bits(){
                self.rate=None;self.rate_lock=true;self.active.mrp=1;self.requested.mrp=1;self.uncertain=true;
                return Err("Otro cambio afectó el coeficiente MRP. No se sobrescribió.".into());
            }
            let target=scale_rate(old.original,self.active.mrp);
            if cur.to_bits()!=target.to_bits(){
                if self.process.ptr(self.diff_slot.unwrap())?!=old.row{return Err("La fila MRP cambió durante la operación.".into());}
                self.process.write4(old.row+MRP_OFFSET,target.to_bits().to_le_bytes())?;
                self.rate=Some(Rate{last:target,..old});
                self.writes+=1;
                if self.process.u32(old.row+MRP_OFFSET)?!=target.to_bits(){return Err("No se pudo verificar MRP".into());}
                self.verified_writes[2]+=1;
            }
            if self.active.mrp==1{self.rate=None;}
        }else if self.active.mrp>1 && !self.rate_lock{
            if let Some((row,original))=current{
                self.rate=Some(Rate{row,original,last:original});
                return self.update_rate();
            }
        }
        Ok(())
    }
    fn apply(&mut self){
        self.apply_units();
        if let Err(e)=self.update_rate(){self.uncertain=true;self.warn(e);}
    }
    pub fn tick(&mut self,scan:bool)->Result<(),String>{
        if !self.alive(){return Err("El juego se cerró.".into());}
        if scan{self.scan_units()?;}
        self.refresh_report();
        self.resolve_requested();
        self.apply();self.refresh_report();Ok(())
    }
    pub fn stop(&mut self){
        self.requested=Multipliers::default();
        self.active=Multipliers::default();
        if self.alive(){self.apply();}
        self.refresh_report();
    }
    fn refresh_report(&mut self){
        let mut examples:Vec<_>=self.units.values().filter(|u|self.is_enemy(u.id)).map(|u|(u.exp.original,u.gil.original)).collect();
        examples.sort_unstable();
        self.report.enemies=examples.len();
        self.report.exp_ready=examples.iter().any(|(e,_)|*e>0);
        self.report.gil_ready=examples.iter().any(|(_,g)|*g>0);
        examples.truncate(15);
        self.report.examples=examples;
        self.report.rate=self.current_rate().map(|x|self.rate.map_or(x.1,|r|r.original));
        self.report.rate_supported=self.diff_slot.is_some()&&!self.rate_lock;
        self.report.class_found=self.class.is_some();
        self.report.active=self.active;
        self.report.requested=self.requested;
        self.report.writes=self.writes;
        self.report.verified_writes=self.verified_writes;
        self.report.restoration_uncertain=self.uncertain;
        self.report.message=if !self.warnings.is_empty(){self.warnings.last().unwrap().clone()}
            else if self.requested!=self.active{"Solicitud en espera: se activará cada multiplicador al validar su fuente.".into()}
            else if self.active.active(){"Multiplicadores armados. Se aplican a las fuentes de recompensa.".into()}
            else if self.class.is_some(){"Lectura validada. Entrá en combate para comprobar EXP y Gil.".into()}
            else{"Esperando la clase de unidades del juego.".into()};
    }
    pub fn report(&self)->Report{self.report.clone()}
}
impl Drop for Engine{fn drop(&mut self){self.stop();}}
