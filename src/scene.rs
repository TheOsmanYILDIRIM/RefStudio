use mlua::{ChunkMode, HookTriggers, Lua, LuaOptions, StdLib, VmState};
use serde::{Deserialize, Serialize};
use std::{cell::{Cell, RefCell}, collections::BTreeMap, fs, path::Path, rc::Rc};

type Res<T> = Result<T, String>;
type V = [f64; 3];
const LIMIT: usize = 512;
const MAX_FILE: u64 = 2_000_000;
fn err(s: impl Into<String>) -> mlua::Error { mlua::Error::RuntimeError(s.into()) }
fn valid(v: V) -> bool { v.iter().all(|x| x.is_finite() && x.abs() <= 10000.0) }
fn positive(v: V) -> bool { valid(v) && v.iter().all(|x| *x >= 0.001) }
fn id(s: &str) -> bool { !s.is_empty() && s.len() <= 48 && s.as_bytes()[0].is_ascii_alphabetic() && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c == b'-') }
fn rgb(v: V) -> bool { valid(v) && v.iter().all(|x| (0.0..=1.0).contains(x)) }
fn read(p: &Path) -> Res<String> {
    if fs::metadata(p).map_err(|e| e.to_string())?.len() > MAX_FILE { return Err("input too large".into()); }
    fs::read_to_string(p).map_err(|e| e.to_string())
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Asset { label: String, kind: String, size: V, color: V }
impl Asset {
    fn check(&self) -> bool { matches!(self.kind.as_str(),"box"|"sphere"|"cone"|"ridge") && positive(self.size) && rgb(self.color) && self.label.len()<=128 }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Catalog { revision: String, assets: BTreeMap<String,Asset> }
fn catalog() -> Res<Catalog> {
    let source= match std::env::var_os("REFSTUDIO_LIBRARY") {
        Some(p) => read(&std::path::PathBuf::from(p).join("catalog.json"))?,
        None => include_str!("../library/catalog.json").to_owned()
    };
    let c: Catalog=serde_json::from_str(&source).map_err(|e|e.to_string())?;
    if !id(&c.revision) || c.assets.len()>2048 || c.assets.iter().any(|(k,a)|!id(k)||!a.check()) { return Err("invalid catalog".into()); }
    Ok(c)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Camera { eye: V, target: V, up: V, width: u32, height: u32, ortho_height: f64 }
impl Default for Camera {
    fn default()->Self { Self { eye:[3.,-8.,3.],target:[0.,0.,2.],up:[0.,0.,1.],width:540,height:1200,ortho_height:7. } }
}
impl Camera {
    fn check(&self)->bool {
        if !valid(self.eye)||!valid(self.target)||!valid(self.up)||!self.ortho_height.is_finite()||!(0.01..=10000.).contains(&self.ortho_height)||!(1..=4096).contains(&self.width)||!(1..=4096).contains(&self.height)||self.width as u64*self.height as u64>8_500_000 {return false;}
        let d=std::array::from_fn::<_,3,_>(|i|self.target[i]-self.eye[i]);
        let u=self.up;
        let cross=[d[1]*u[2]-d[2]*u[1],d[2]*u[0]-d[0]*u[2],d[0]*u[1]-d[1]*u[0]];
        cross.iter().map(|x|x*x).sum::<f64>()>1e-10
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Object { asset_id:String, asset:Asset, pos:V, scale:V, yaw:f64, color:V, #[serde(default = "default_seed")] seed:u32 }
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Scene { schema:u32, revision:u32, catalog:String, camera:Camera, objects:BTreeMap<String,Object> }
impl Scene {
    fn new(c:&Catalog)->Self { Self{schema:1,revision:0,catalog:c.revision.clone(),camera:Camera::default(),objects:BTreeMap::new()} }
    fn check(&self)->Res<()> {
        if self.schema!=1||!id(&self.catalog)||!self.camera.check()||self.objects.len()>LIMIT { return Err("invalid scene or camera (max 4096px, 8.5M pixels)".into()); }
        for (k,o) in &self.objects {
            if !id(k)||!id(&o.asset_id)||!o.asset.check()||!valid(o.pos)||!positive(o.scale)||!positive(std::array::from_fn(|i|o.scale[i]*o.asset.size[i]))||!rgb(o.color)||!o.yaw.is_finite()||o.yaw.abs()>36000. { return Err(format!("invalid object {k}")); }
        }
        Ok(())
    }
    fn source(&self)->String {
        let mut out=String::from("# RefStudio generated; Z-up, metres.\n");
        for (i,o) in self.objects.values().enumerate() {
            let s:V=std::array::from_fn(|i|o.scale[i]*o.asset.size[i]);
            let shape= match o.asset.kind.as_str() {
                "ridge"=>format!("load(\"terrain_{i}.obj\") | scale({},{},{}) | move(0,0,{})",s[0],s[1],s[2],-s[2]/2.),
                "box"=>format!("box({},{},{})",s[0],s[1],s[2]),
                "sphere"=>format!("sphere(0.5,segs=20) | scale({},{},{})",s[0],s[1],s[2]),
                _=>format!("cone(0.5,0.02,1,segs=16) | scale({},{},{})",s[0],s[1],s[2])
            };
            out.push_str(&format!("p{i} = {shape} | rot(0,0,{}) | move({},{},{}) | color({},{},{})\n",o.yaw,o.pos[0],o.pos[1],o.pos[2]+s[2]/2.,o.color[0],o.color[1],o.color[2]));
        }
        out
    }
    fn emit(&self, script:&Path, camera:&Path)->Res<()> {
        if script==camera || script.exists() || camera.exists() {return Err("output paths must be new and distinct".into());}
        let parent=script.parent().unwrap_or(Path::new("."));
        let file=script.file_name().and_then(|s|s.to_str()).ok_or("invalid scene filename")?;
        if !file.bytes().all(|c|c.is_ascii_alphanumeric()||b"._-".contains(&c)) {return Err("scene filename must use ASCII letters, digits, dot, underscore or hyphen".into());}
        let mut src=self.source();
        let mut pending=Vec::new();
        for (i,o) in self.objects.values().enumerate(){
            if o.asset.kind=="ridge"{
                let name=format!("{file}.terrain_{i}.obj");
                let path=parent.join(&name);
                if path.exists(){return Err(format!("output exists: {}",path.display()));}
                src=src.replace(&format!("\"terrain_{i}.obj\""),&format!("\"{name}\""));
                pending.push((path,crate::terrain::ridge_obj(o.seed)?));
            }
        }
        for (path,bytes) in pending {save_new(&path,bytes.as_bytes())?;}
        save_new(script,src.as_bytes())?;
        save_new(camera,&json(&self.camera)?)
    }
}
fn default_seed()->u32 {42}
fn modify(s:&mut Scene, selector:&str, mut f:impl FnMut(&mut Object)->mlua::Result<()>) -> mlua::Result<()> {
    let mut n=0;
    for (key,o) in &mut s.objects {
        if key==selector || selector.strip_suffix('*').is_some_and(|p|key.starts_with(p)) {f(o)?;n+=1;}
    }
    if n==0 {return Err(err(format!("unknown selector {selector}")));}
    Ok(())
}
fn patch(s:&Scene,c:&Catalog,code:&str)->Res<Scene> {
    if code.len()>MAX_FILE as usize {return Err("script too large".into());}
    if s.catalog!=c.revision {return Err("catalog revision mismatch; use original catalog".into());}
    let state=Rc::new(RefCell::new(s.clone()));
    let lua=Lua::new_with(StdLib::MATH|StdLib::STRING|StdLib::TABLE,LuaOptions::default()).map_err(|e|e.to_string())?;
    lua.set_memory_limit(16*1024*1024).map_err(|e|e.to_string())?;
    let ticks=Cell::new(0u32);
    lua.set_hook(HookTriggers::new().every_nth_instruction(1000),move |_,_| {
        let n=ticks.get()+1;ticks.set(n);
        if n>1000 {Err(err("instruction budget exceeded"))} else {Ok(VmState::Continue)}
    });
    let g=lua.globals();
    // No package/io/os/debug/coroutine or untrusted bytecode. Remove base functions
    // that could load code/files, hide failures or repeatedly catch the budget error.
    for name in ["dofile","loadfile","load","require","collectgarbage","pcall","xpcall","print","warn","io","os","debug","package","coroutine"] {
        g.set(name,mlua::Value::Nil).map_err(|e|e.to_string())?;
    }
    let bindings=(||->mlua::Result<()> {
        let st=state.clone();let assets=c.assets.clone();
        g.set("add",lua.create_function(move |_,(asset_id,key,x,y,z):(String,String,f64,f64,f64)|{
            let asset=assets.get(&asset_id).ok_or_else(||err(format!("unknown asset {asset_id}")))?.clone();
            let mut s=st.borrow_mut();
            if !id(&key)||s.objects.contains_key(&key)||s.objects.len()>=LIMIT||!valid([x,y,z]) {return Err(err("invalid or duplicate object ID/position"));}
            s.objects.insert(key,Object{asset_id,color:asset.color,asset,pos:[x,y,z],scale:[1.;3],yaw:0.,seed:default_seed()});Ok(())
        })?)?;
        for (name,kind) in [("box","box"),("sphere","sphere"),("cone","cone")] {
            let st=state.clone();
            g.set(name,lua.create_function(move |_,(key,x,y,z):(String,f64,f64,f64)|{
                let size=[x,y,z];let mut s=st.borrow_mut();
                if !id(&key)||s.objects.contains_key(&key)||s.objects.len()>=LIMIT||!positive(size){return Err(err("invalid primitive"));}
                let asset=Asset{label:kind.into(),kind:kind.into(),size,color:[0.7;3]};
                s.objects.insert(key,Object{asset_id:format!("primitive.{kind}"),color:asset.color,asset,pos:[0.;3],scale:[1.;3],yaw:0.,seed:default_seed()});Ok(())
            })?)?;
        }
        for name in ["move","scale","color"] {
            let st=state.clone();
            g.set(name,lua.create_function(move |_,(key,x,y,z):(String,f64,f64,f64)|{
                let v=[x,y,z];if !valid(v){return Err(err("invalid vector"));}
                modify(&mut st.borrow_mut(),&key,|o|{match name{
                    "move"=>{for i in 0..3{o.pos[i]+=v[i];}},
                    "scale"=>{if !positive(v){return Err(err("scale must be positive"));}for i in 0..3{o.scale[i]*=v[i];}},
                    _=>{if !rgb(v){return Err(err("RGB must be 0..1"));}o.color=v;}
                }Ok(())})
            })?)?;
        }
        let st=state.clone();
        g.set("param",lua.create_function(move |_,(key,name,value):(String,String,f64)|{
            let axis=match name.as_str(){"width"=>0,"depth"=>1,"height"=>2,_=>return Err(err("unknown parameter"))};
            if !value.is_finite()||!(0.001..=10000.).contains(&value){return Err(err("invalid parameter"));}
            modify(&mut st.borrow_mut(),&key,|o|{o.scale[axis]=value/o.asset.size[axis];Ok(())})
        })?)?;
        let st=state.clone();
        g.set("seed",lua.create_function(move |_,(key,value):(String,u32)|modify(&mut st.borrow_mut(),&key,|o|{o.seed=value;Ok(())}))?)?;
        let st=state.clone();
        g.set("yaw",lua.create_function(move |_,(key,v):(String,f64)|modify(&mut st.borrow_mut(),&key,|o|{o.yaw=v;Ok(())}))?)?;
        let st=state.clone();
        g.set("remove",lua.create_function(move |_,key:String|{
            if st.borrow_mut().objects.remove(&key).is_none(){return Err(err("unknown object"));}Ok(())
        })?)?;
        let st=state.clone();
        g.set("cam",lua.create_function(move |_,(x,y,z,tx,ty,tz,ortho):(f64,f64,f64,f64,f64,f64,f64)|{
            let mut s=st.borrow_mut();s.camera.eye=[x,y,z];s.camera.target=[tx,ty,tz];s.camera.ortho_height=ortho;Ok(())
        })?)?;
        let st=state.clone();
        g.set("ratio",lua.create_function(move |_,(w,h):(u32,u32)|{let mut s=st.borrow_mut();s.camera.width=w;s.camera.height=h;Ok(())})?)?;
        Ok(())
    })(); bindings.map_err(|e|e.to_string())?;
    lua.load(code).set_mode(ChunkMode::Text).exec().map_err(|e|e.to_string())?;
    let mut next=state.borrow().clone();
    next.revision=next.revision.checked_add(1).ok_or("revision overflow")?;
    next.check()?;Ok(next)
}
fn save_new(p:&Path,bytes:&[u8])->Res<()> {
    use std::io::Write;
    // Refuse replacing existing snapshots; transaction output is a new revision.
    let tmp=p.with_extension(format!("tmp-{}",std::process::id()));
    let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&tmp).map_err(|e|e.to_string())?;
    let result=(||->std::io::Result<()>{f.write_all(bytes)?;f.sync_all()?;drop(f);fs::hard_link(&tmp,p)?;Ok(())})();
    let _=fs::remove_file(&tmp);
    result.map_err(|e|e.to_string())
}
fn load(p:&Path)->Res<Scene>{let s:Scene=serde_json::from_str(&read(p)?).map_err(|e|e.to_string())?;s.check()?;Ok(s)}
fn json<T:Serialize>(v:&T)->Res<Vec<u8>>{serde_json::to_vec_pretty(v).map_err(|e|e.to_string())}
pub fn command(args:&[String])->Res<()> {
    let p=|i:usize|Path::new(&args[i]);
    match (args.first().map(String::as_str),args.len()){
        (Some("new"),3)=>{let c=catalog()?;let s=patch(&Scene::new(&c),&c,&read(p(1))?)?;save_new(p(2),&json(&s)?)}
        (Some("patch"),5)=>{let s=load(p(1))?;let rev=args[2].parse::<u32>().map_err(|_|"expected numeric revision")?;if s.revision!=rev{return Err("stale revision".into());}let next=patch(&s,&catalog()?,&read(p(3))?)?;save_new(p(4),&json(&next)?)}
        (Some("emit"),4)=>{let s=load(p(1))?;s.emit(p(2),p(3))}
        (Some("summary"),2)=>{let s=load(p(1))?;println!("rev={} catalog={} camera={}x{}",s.revision,s.catalog,s.camera.width,s.camera.height);for (k,o) in s.objects{println!("{k} {} pos={:?} scale={:?} yaw={} seed={}",o.asset_id,o.pos,o.scale,o.yaw,o.seed);}Ok(())}
        (Some("catalog"),1)=>{for (k,a) in catalog()?.assets{println!("{k} {}",a.label);}Ok(())}
        (Some("catalog"),2)=>{let c=catalog()?;let a=c.assets.get(&args[1]).ok_or("unknown asset")?;println!("{}",String::from_utf8(json(a)?).map_err(|e|e.to_string())?);Ok(())}
        _=>Err("invalid scene command; ref --help".into())
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn patch_isolated_and_persistent_camera(){
        let c=catalog().unwrap();let s=patch(&Scene::new(&c),&c,r#"add("mnt.01","m1",0,5,0); cam(1,-8,3,0,0,2,8); ratio(540,1200)"#).unwrap();
        let t=patch(&s,&c,r#"param("m1","height",2)"#).unwrap();
        assert_eq!(s.camera,t.camera);assert_eq!(t.objects["m1"].scale[2],0.5);assert_eq!(s.objects["m1"].scale[2],1.);assert_eq!(t.revision,2);
        assert!(patch(&s,&c,r#"move("m1",1,0,0); add("bad","x",0,0,0)"#).is_err());assert_eq!(s.objects["m1"].pos,[0.,5.,0.]);
    }
    #[test]fn lua_limits_and_file_access(){let c=catalog().unwrap();let s=Scene::new(&c);
        for code in ["while true do end","os.execute('echo bad')","loadfile('/etc/passwd')","pcall(function() end)","ratio(4096,4096)"]{assert!(patch(&s,&c,code).is_err(),"{code}");}
    }
    #[test]fn deterministic_source(){let c=catalog().unwrap();let code=r#"for i=1,3 do add("mnt.01","m"..i,i*2,4,0) end"#;
        let a=patch(&Scene::new(&c),&c,code).unwrap();let b=patch(&Scene::new(&c),&c,code).unwrap();assert_eq!(a,b);assert_eq!(a.source(),b.source());}
}
