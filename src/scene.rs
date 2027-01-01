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
    fn check(&self) -> bool { matches!(self.kind.as_str(),"box"|"sphere"|"cone"|"ridge"|"woman"|"man"|"beast"|"plane"|"billboard") && positive(self.size) && rgb(self.color) && self.label.len()<=128 }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Catalog { revision: String, assets: BTreeMap<String,Asset>, #[serde(skip)] digest:String }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest { schema:u32, revision:String, catalog_sha256:String }
fn sha(bytes:&[u8])->String { use sha2::{Digest,Sha256};format!("{:x}",Sha256::digest(bytes)) }
fn hex_digest(v:&str)->bool {v.len()==64&&v.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c))}
fn checked_catalog(manifest:&str,source:&str)->Res<Catalog>{
    let m:Manifest=serde_json::from_str(manifest).map_err(|e|e.to_string())?;
    let digest=sha(source.as_bytes());
    if m.schema!=1||!id(&m.revision)||!hex_digest(&m.catalog_sha256)||m.catalog_sha256!=digest{return Err("library catalog checksum/schema mismatch".into());}
    let mut c:Catalog=serde_json::from_str(source).map_err(|e|e.to_string())?;
    if c.revision!=m.revision || c.assets.len()>2048 || c.assets.iter().any(|(k,a)|!id(k)||!a.check()) { return Err("invalid catalog or manifest revision mismatch".into()); }
    c.digest=digest;Ok(c)
}
fn external_catalog(dir:&Path,expected:&str)->Res<Catalog>{
    if !hex_digest(expected){return Err("expected lowercase SHA-256 from trusted manifest source".into());}
    let m=read(&dir.join("manifest.json"))?;
    if sha(m.as_bytes())!=expected{return Err("library manifest checksum mismatch".into());}
    let s=read(&dir.join("catalog.json"))?;
    checked_catalog(&m,&s)
}
// Import a trusted, already downloaded catalog pair into an immutable content-addressed cache.
fn install_library(source:&Path,expected:&str,cache:&Path)->Res<()> {
    if !hex_digest(expected){return Err("invalid trusted manifest SHA-256".into());}
    let m=read(&source.join("manifest.json"))?;
    if sha(m.as_bytes())!=expected{return Err("library manifest checksum mismatch".into());}
    let data=read(&source.join("catalog.json"))?;
    let c=checked_catalog(&m,&data)?;
    fs::create_dir_all(cache).map_err(|e|e.to_string())?;
    let dest=cache.join(expected);
    if dest.exists(){
        external_catalog(&dest,expected)?;
        println!("already installed {} {}",c.revision,dest.display());return Ok(());
    }
    let tmp=cache.join(format!(".stage-{}-{}",expected,std::process::id()));
    fs::create_dir(&tmp).map_err(|e|e.to_string())?;
    let result=(||->Res<()>{
        save_new(&tmp.join("manifest.json"),m.as_bytes())?;
        save_new(&tmp.join("catalog.json"),data.as_bytes())?;
        external_catalog(&tmp,expected)?;
        fs::rename(&tmp,&dest).map_err(|e|e.to_string())?;
        Ok(())
    })();
    if result.is_err(){let _=fs::remove_dir_all(&tmp);}
    result?;
    println!("installed {} {}",c.revision,dest.display());
    Ok(())
}
// Optional network operation only. The caller supplies a trusted commit and
// manifest digest independently; render/new/patch never download anything.
fn github_revision(s:&str)->bool {
    s.len()==40 && s.bytes().all(|c|c.is_ascii_digit()||(b'a'..=b'f').contains(&c))
}
fn fetch_library(revision:&str,expected:&str,cache:&Path)->Res<()>{
    if !github_revision(revision)||!hex_digest(expected){
        return Err("library-fetch requires a full lowercase Git commit and trusted manifest SHA-256".into());
    }
    let dest=cache.join(expected);
    if dest.exists(){
        let c=external_catalog(&dest,expected)?;
        println!("already installed {} {} (offline cache hit)",c.revision,dest.display());
        return Ok(());
    }
    fs::create_dir_all(cache).map_err(|e|e.to_string())?;
    let staging=cache.join(format!(".fetch-{}-{}",expected,std::process::id()));
    fs::create_dir(&staging).map_err(|e|e.to_string())?;
    let result=(||->Res<()>{
        let base=format!("https://raw.githubusercontent.com/TheOsmanYILDIRIM/RefStudio/{revision}/library");
        let download=|name:&str|->Res<()>{
            let path=staging.join(name);
            let status=std::process::Command::new("curl")
                .args(["--disable","--fail","--silent","--show-error","--proto","=https","--max-redirs","0","--connect-timeout","10","--max-time","30","--max-filesize","2000000","--output"])
                .arg(&path).arg(format!("{base}/{name}"))
                .status().map_err(|e|format!("library-fetch requires curl for a cache miss: {e}"))?;
            if !status.success(){return Err(format!("GitHub library download failed: {name} ({status})"));}
            Ok(())
        };
        download("manifest.json")?;
        let m=read(&staging.join("manifest.json"))?;
        if sha(m.as_bytes())!=expected{return Err("downloaded manifest checksum mismatch".into());}
        download("catalog.json")?;
        install_library(&staging,expected,cache)
    })();
    let cleanup=fs::remove_dir_all(&staging);
    result?;
    cleanup.map_err(|e|e.to_string())?;
    Ok(())
}
fn rig_digest(p:&Path)->Res<String>{
    if fs::metadata(p).map_err(|e|e.to_string())?.len()>32_000_000{return Err("rig exceeds 32 MB".into());}
    let b=fs::read(p).map_err(|e|e.to_string())?;
    if b.len()<20||!b.starts_with(b"glTF")||b.len()>32_000_000{return Err("expected bounded GLB rig".into());}
    Ok(sha(&b))
}
fn catalog() -> Res<Catalog> {
    match std::env::var_os("REFSTUDIO_LIBRARY") {
        Some(p) => {
            let expected=std::env::var("REFSTUDIO_LIBRARY_SHA256").map_err(|_|"external library requires REFSTUDIO_LIBRARY_SHA256")?;
            external_catalog(Path::new(&p),&expected)
        }
        None => checked_catalog(include_str!("../library/manifest.json"),include_str!("../library/catalog.json"))
    }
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
struct Object { asset_id:String, asset:Asset, pos:V, scale:V, yaw:f64, color:V, #[serde(default = "default_seed")] seed:u32, #[serde(default)] frame:usize, #[serde(default)] look:Option<V>, #[serde(default)] lean:f64 }
impl Object {
    fn is_actor(&self)->bool { matches!(self.asset.kind.as_str(),"woman"|"man"|"beast") }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Layer { shape:String, rect:[f64;4], rgba:[f64;4], order:i32, #[serde(default,skip_serializing_if="Option::is_none")] svg:Option<String> }
impl Layer {
    fn check(&self)->bool {
        let [x,y,w,h]=self.rect;
        (match self.shape.as_str() { "rect"|"ellipse"=>self.svg.is_none(), "svg"=>self.svg.as_deref().is_some_and(|v|crate::svg_layer::validate(v).is_ok()), _=>false }) &&
        self.rect.iter().chain(self.rgba.iter()).all(|v|v.is_finite()&&(0.0..=1.0).contains(v)) &&
        w>=0.001 && h>=0.001 && x+w<=1.000000001 && y+h<=1.000000001 && (-32..=32).contains(&self.order)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Scene { schema:u32, revision:u32, catalog:String, #[serde(default,skip_serializing_if="Option::is_none")] catalog_sha256:Option<String>, #[serde(default,skip_serializing_if="Option::is_none")] rig_sha256:Option<[String;2]>, camera:Camera, objects:BTreeMap<String,Object>, #[serde(default,skip_serializing_if="BTreeMap::is_empty")] layers:BTreeMap<String,Layer> }
impl Scene {
    fn new(c:&Catalog)->Self { Self{schema:1,revision:0,catalog:c.revision.clone(),catalog_sha256:Some(c.digest.clone()),rig_sha256:None,camera:Camera::default(),objects:BTreeMap::new(),layers:BTreeMap::new()} }
    fn check(&self)->Res<()> {
        if self.schema!=1||!id(&self.catalog)||!self.camera.check()||self.objects.len()>LIMIT { return Err("invalid scene or camera (max 4096px, 8.5M pixels)".into()); }
        if self.catalog_sha256.as_ref().is_some_and(|v|!hex_digest(v)) || self.rig_sha256.as_ref().is_some_and(|v|v.iter().any(|s|!hex_digest(s))){return Err("invalid source checksum".into());}
        for (k,o) in &self.objects {
            if !id(k)||!id(&o.asset_id)||!o.asset.check()||!valid(o.pos)||!positive(o.scale)||!positive(std::array::from_fn(|i|o.scale[i]*o.asset.size[i]))||!rgb(o.color)||!o.yaw.is_finite()||o.yaw.abs()>36000. { return Err(format!("invalid object {k}")); }
        }
        if self.objects.values().any(|o|matches!(o.asset.kind.as_str(),"plane"|"billboard") && (o.scale[1]*o.asset.size[1]>0.02 || o.scale[0]*o.asset.size[0]>100. || o.scale[2]*o.asset.size[2]>100.)){return Err("2.5D card thickness max .02 m; width/height max 100 m".into());}
        let mut count=0;
        for (k,o) in &self.objects {
            if o.is_actor(){
                count+=1;
                if k.len()>=40 || !k.bytes().all(|c|c.is_ascii_alphanumeric()) || o.pos.iter().any(|v|v.abs()>=1000.) ||
                    o.scale.iter().any(|v|(*v-o.scale[0]).abs()>1e-9) || !(0.2..=4.).contains(&o.scale[0]) ||
                    o.frame >= if o.asset.kind=="beast"{24}else{16} ||
                    o.yaw.abs()>360. || !o.lean.is_finite() || o.lean.abs()>1. ||
                    o.look.is_none_or(|v|!valid(v)||v.iter().any(|x|x.abs()>=1000.)) {
                    return Err(format!("invalid actor {k}: alphanumeric ID, uniform scale, valid pose and explicit look required"));
                }
            }
        }
        if count>16{return Err("actor limit exceeded".into());}
        if self.layers.len()>32 || self.layers.values().filter(|v|v.svg.is_some()).count()>8 || self.layers.iter().any(|(k,v)|!id(k)||self.objects.contains_key(k)||!v.check()){return Err("invalid screen layer or duplicate ID".into());}
        Ok(())
    }
    fn source(&self)->String {
        let mut out=String::from("# RefStudio generated; Z-up, metres.\n");
        for (i,(key,o)) in self.objects.iter().enumerate() {
            if o.is_actor(){continue;}
            let name=format!("rsobj_{}",key.bytes().map(|b|format!("{b:02x}")).collect::<Vec<_>>().join(""));
            let s:V=std::array::from_fn(|i|o.scale[i]*o.asset.size[i]);
            if matches!(o.asset.kind.as_str(),"plane"|"billboard"){
                out.push_str(&format!("{name} = load(\"card_{i}.obj\") | color({},{},{})\n",o.color[0],o.color[1],o.color[2]));
                continue;
            }
            let shape= match o.asset.kind.as_str() {
                "ridge"=>format!("load(\"terrain_{i}.obj\") | scale({},{},{}) | move(0,0,{})",s[0],s[1],s[2],-s[2]/2.),
                "box"=>format!("box({},{},{})",s[0],s[1],s[2]),
                "sphere"=>format!("sphere(0.5,segs=20) | scale({},{},{})",s[0],s[1],s[2]),
                _=>format!("cone(0.5,0.02,1,segs=16) | scale({},{},{})",s[0],s[1],s[2])
            };
            out.push_str(&format!("{name} = {shape} | rot(0,0,{}) | move({},{},{}) | color({},{},{})\n",o.yaw,o.pos[0],o.pos[1],o.pos[2]+s[2]/2.,o.color[0],o.color[1],o.color[2]));
        }
        out
    }
    fn emit_geometry(&self, script:&Path, camera:&Path)->Res<()> {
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
            }else if matches!(o.asset.kind.as_str(),"plane"|"billboard"){
                let name=format!("{file}.card_{i}.obj");let path=parent.join(&name);
                if path.exists(){return Err(format!("output exists: {}",path.display()));}
                src=src.replace(&format!("\"card_{i}.obj\""),&format!("\"{name}\""));
                pending.push((path,card_obj(o,&self.camera)));
            }
        }
        for (path,bytes) in pending {save_new(&path,bytes.as_bytes())?;}
        save_new(script,src.as_bytes())?;
        save_new(camera,&json(&self.camera)?)
    }
    fn render_scene(&self,human:&Path,beast:&Path,dir:&Path)->Res<()> {
        let has_actors=self.objects.values().any(Object::is_actor);
        if has_actors {
            if let Some(expected)=&self.rig_sha256 {
                if expected!=&[rig_digest(human)?,rig_digest(beast)?]{return Err("rig checksum mismatch; use original pinned rigs".into());}
            }
        }
        if self.objects.is_empty(){return Err("no 3D objects; for standalone 2D use ref draw".into());}
        let mut actors=Vec::new();
        for (key,o) in &self.objects {
            if o.is_actor(){
                actors.push(serde_json::json!({"id":key,"kind":o.asset.kind,"frame":o.frame,"position":o.pos,"yaw":o.yaw,"scale":o.scale[0],"color":o.color,"look":o.look,"lean":o.lean}));
            }
        }
        let spec=serde_json::json!({"actors":actors,"props":[]});
        fs::create_dir(dir).map_err(|e|e.to_string())?;
        let geometry=dir.join("geometry.sculta");let camera=dir.join("camera.json");
        self.emit_geometry(&geometry,&camera)?;
        let spec_path=dir.join("actors.json");save_new(&spec_path,&json(&spec)?)?;
        let source=fs::read_to_string(geometry).map_err(|e|e.to_string())?;
        let model=dir.join("scene.sculta");
        if has_actors {
            crate::pose::ensemble_with_geometry(&spec_path,human,beast,&camera,dir,Some(&source))?;
        }else{
            save_new(&model,source.as_bytes())?;
            crate::render(&model,&camera,&dir.join("beauty.png"))?;
        }
        if !self.layers.is_empty(){self.compose_layers(&model,&camera,dir)?;}
        Ok(())
    }
    fn compose_layers(&self,model:&Path,camera:&Path,dir:&Path)->Res<()>{
        use image::{RgbaImage,imageops::overlay};
        let (w,h)=(self.camera.width,self.camera.height);
        let mut layers:Vec<_>=self.layers.iter().collect();
        layers.sort_by_key(|(k,v)|(v.order,*k));
        let raster=|name:&str,under:bool|->Res<Option<RgbaImage>>{
            let selected:Vec<_>=layers.iter().filter(|(_,v)|(v.order<0)==under).collect();
            if selected.is_empty(){return Ok(None);}
            // When SVG layers are mixed with primitives, composite each in the same sorted order.
            // Clipen's pinned SVG importer and native rasterizer operate directly at output resolution.
            if selected.iter().any(|(_,v)|v.svg.is_some()){
                let mut img=RgbaImage::new(w,h);
                for (_,v) in selected{
                    let [x,y,a,b]=v.rect;
                    let (x0,y0)=((x*w as f64).round() as u32,(y*h as f64).round() as u32);
                    let (x1,y1)=(((x+a)*w as f64).round() as u32,((y+b)*h as f64).round() as u32);
                    let (rw,rh)=(x1.saturating_sub(x0).max(1),y1.saturating_sub(y0).max(1));
                    let content=if let Some(svg)=&v.svg {svg.clone()} else {
                        let col=v.rgba.map(|z|(z*255.).round() as u8);
                        let fill=format!("#{:02x}{:02x}{:02x}",col[0],col[1],col[2]);
                        let shape=if v.shape=="rect"{format!("<rect x=\"0\" y=\"0\" width=\"{rw}\" height=\"{rh}\"/>")}
                            else{format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"/>",rw as f64/2.,rh as f64/2.,rw as f64/2.,rh as f64/2.)};
                        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {rw} {rh}\" fill=\"{fill}\" opacity=\"{}\">{shape}</svg>",v.rgba[3])
                    };
                    let layer=crate::svg_layer::raster(&content,rw,rh)?;
                    overlay(&mut img,&layer,x0 as i64,y0 as i64);
                }
                img.save(dir.join(format!("{name}.png"))).map_err(|e|e.to_string())?;
                return Ok(Some(img));
            }
            use std::fmt::Write;
            let mut dsl=format!("artboard(w={w},h={h},units=\"px\",bg=\"#00000000\");\n");
            for (i,(_,v)) in selected.iter().enumerate(){
                let [x,y,a,b]=v.rect;
                let (x,y,a,b)=(x*w as f64,y*h as f64,a*w as f64,b*h as f64);
                let rgba=v.rgba.map(|v|(v*255.).round() as u8);
                let col=format!("#{:02x}{:02x}{:02x}{:02x}",rgba[0],rgba[1],rgba[2],rgba[3]);
                let shape=if v.shape=="rect"{format!("rect({a:.6},{b:.6},at=({x:.6},{y:.6}))")}
                    else{format!("ellipse(rx={:.6},ry={:.6},at=({:.6},{:.6}))",a/2.,b/2.,x+a/2.,y+b/2.)};
                writeln!(dsl,"layer{i} = {shape} | fill(\"{col}\") | stroke(\"#00000000\",width=1);").unwrap();
            }
            let src=dir.join(format!("{name}.clipen"));let png=dir.join(format!("{name}.png"));
            save_new(&src,dsl.as_bytes())?;
            let size=format!("{w}x{h}");
            crate::run("clipen",&[Path::new("eval"),&src,Path::new("--size"),Path::new(&size),Path::new("--png"),&png])?;
            let im=image::open(png).map_err(|e|e.to_string())?.into_rgba8();
            if im.dimensions()!=(w,h){return Err("layer raster size mismatch".into());}
            Ok(Some(im))
        };
        let mut composite=if let Some(mut back)=raster("layers-under",true)?{
            let alpha=dir.join("geometry-alpha.png");
            crate::run_scene_pass(model,&[Path::new("render"),Path::new("--scene"),Path::new("--camera"),camera,Path::new("--out"),&alpha],Some("alpha"),None)?;
            let im=image::open(alpha).map_err(|e|e.to_string())?.into_rgba8();
            if im.dimensions()!=(w,h){return Err("geometry alpha size mismatch".into());}
            overlay(&mut back,&im,0,0);
            back
        }else{image::open(dir.join("beauty.png")).map_err(|e|e.to_string())?.into_rgba8()};
        if let Some(front)=raster("layers-over",false)?{overlay(&mut composite,&front,0,0);}
        composite.save(dir.join("composite.png")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
// A world-space card is an opaque, closed, very thin rectangular slab.
// For billboards the right/up axes follow the saved orthographic output camera.
// The center of its lower edge is the object position; debug views see the
// actual generated geometry, not a screen overlay.
fn card_obj(o:&Object,c:&Camera)->String{
    use std::fmt::Write;
    let sub=|a:V,b:V|->V{std::array::from_fn(|i|a[i]-b[i])};
    let cross=|a:V,b:V|->[f64;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]};
    let norm=|a:V|->V{let n=a.iter().map(|x|x*x).sum::<f64>().sqrt();a.map(|x|x/n)};
    let (r,u,n)=if o.asset.kind=="billboard"{
        let f=norm(sub(c.target,c.eye));let r=norm(cross(f,c.up));let u=cross(r,f);
        let t=o.yaw.to_radians();let(si,co)=t.sin_cos();
        (std::array::from_fn(|i|r[i]*co+u[i]*si),std::array::from_fn(|i|u[i]*co-r[i]*si),f.map(|v|-v))
    }else{
        let t=o.yaw.to_radians();let(si,co)=t.sin_cos();
        ([co,si,0.],[0.,0.,1.],[si,-co,0.])
    };
    let [w,d,h]:V=std::array::from_fn(|i|o.asset.size[i]*o.scale[i]);
    let mut out=String::from("# up: Z\n# RefStudio opaque 2.5D card\n");
    // right × up = outward front normal. Back ring is reversed.
    for z in [-d/2.,d/2.]{
        for (x,y) in [(-w/2.,0.),(w/2.,0.),(w/2.,h),(-w/2.,h)]{
            let p:V=std::array::from_fn(|i|o.pos[i]+r[i]*x+u[i]*y+n[i]*z);
            writeln!(out,"v {:.9} {:.9} {:.9}",p[0],p[1],p[2]).unwrap();
        }
    }
    out.push_str("f 4 3 2 1\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n");
    out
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
    if let Some(expected)=&s.catalog_sha256 {
        if expected!=&c.digest{return Err("catalog checksum mismatch; use original pinned catalog".into());}
    }else{
        // Legacy snapshots did not pin bytes. Only migrate if all existing
        // catalog assets still have identical definitions (primitives are inline).
        for o in s.objects.values(){
            if !o.asset_id.starts_with("primitive.")&&c.assets.get(&o.asset_id)!=Some(&o.asset){return Err("legacy catalog asset mismatch".into());}
        }
    }
    let mut working=s.clone();
    working.catalog_sha256=Some(c.digest.clone());
    let state=Rc::new(RefCell::new(working));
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
            s.objects.insert(key,Object{asset_id,color:asset.color,asset,pos:[x,y,z],scale:[1.;3],yaw:0.,seed:default_seed(),frame:0,look:None,lean:0.});Ok(())
        })?)?;
        for (name,kind) in [("box","box"),("sphere","sphere"),("cone","cone")] {
            let st=state.clone();
            g.set(name,lua.create_function(move |_,(key,x,y,z):(String,f64,f64,f64)|{
                let size=[x,y,z];let mut s=st.borrow_mut();
                if !id(&key)||s.objects.contains_key(&key)||s.objects.len()>=LIMIT||!positive(size){return Err(err("invalid primitive"));}
                let asset=Asset{label:kind.into(),kind:kind.into(),size,color:[0.7;3]};
                s.objects.insert(key,Object{asset_id:format!("primitive.{kind}"),color:asset.color,asset,pos:[0.;3],scale:[1.;3],yaw:0.,seed:default_seed(),frame:0,look:None,lean:0.});Ok(())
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
        g.set("pose",lua.create_function(move |_,(key,frame):(String,usize)|modify(&mut st.borrow_mut(),&key,|o|{
            if !o.is_actor(){return Err(err("pose needs actor"));}o.frame=frame;Ok(())
        }))?)?;
        let st=state.clone();
        g.set("look",lua.create_function(move |_,(key,x,y,z):(String,f64,f64,f64)|modify(&mut st.borrow_mut(),&key,|o|{
            if !o.is_actor(){return Err(err("look needs actor"));}o.look=Some([x,y,z]);Ok(())
        }))?)?;
        let st=state.clone();
        g.set("lean",lua.create_function(move |_,(key,v):(String,f64)|modify(&mut st.borrow_mut(),&key,|o|{
            if !o.is_actor(){return Err(err("lean needs actor"));}o.lean=v;Ok(())
        }))?)?;
        let st=state.clone();
        g.set("seed",lua.create_function(move |_,(key,value):(String,u32)|modify(&mut st.borrow_mut(),&key,|o|{o.seed=value;Ok(())}))?)?;
        let st=state.clone();
        g.set("yaw",lua.create_function(move |_,(key,v):(String,f64)|modify(&mut st.borrow_mut(),&key,|o|{o.yaw=v;Ok(())}))?)?;
        let st=state.clone();
        g.set("remove",lua.create_function(move |_,key:String|{
            if st.borrow_mut().objects.remove(&key).is_none(){return Err(err("unknown object"));}Ok(())
        })?)?;
        let st=state.clone();
        g.set("layer",lua.create_function(move |_,(key,shape,x,y,w,h,r,g,b,a,order):(String,String,f64,f64,f64,f64,f64,f64,f64,f64,i32)|{
            let mut s=st.borrow_mut();
            let v=Layer{shape,rect:[x,y,w,h],rgba:[r,g,b,a],order,svg:None};
            if !id(&key)||s.objects.contains_key(&key)||s.layers.contains_key(&key)||s.layers.len()>=32||!v.check(){return Err(err("invalid or duplicate screen layer"));}
            s.layers.insert(key,v);Ok(())
        })?)?;
        let st=state.clone();
        g.set("svg_layer",lua.create_function(move |_,(key,svg,x,y,w,h,order):(String,String,f64,f64,f64,f64,i32)|{
            let mut s=st.borrow_mut();
            let v=Layer{shape:"svg".into(),rect:[x,y,w,h],rgba:[1.;4],order,svg:Some(svg)};
            if !id(&key)||s.objects.contains_key(&key)||s.layers.contains_key(&key)||s.layers.len()>=32||s.layers.values().filter(|v|v.svg.is_some()).count()>=8||!v.check(){return Err(err("invalid, unsupported or duplicate SVG layer"));}
            s.layers.insert(key,v);Ok(())
        })?)?;
        let st=state.clone();
        g.set("unlayer",lua.create_function(move |_,key:String|{
            if st.borrow_mut().layers.remove(&key).is_none(){return Err(err("unknown screen layer"));}Ok(())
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
        (Some("emit"),4)=>{let s=load(p(1))?;if s.objects.values().any(Object::is_actor)||!s.layers.is_empty(){return Err("actors or screen layers present; use render-scene".into());}s.emit_geometry(p(2),p(3))}
        (Some("library-check"),3)=>{let c=external_catalog(p(1),&args[2])?;println!("verified catalog {} sha256={} assets={}",c.revision,c.digest,c.assets.len());Ok(())}
        (Some("library-install"),4)=>install_library(p(1),&args[2],p(3)),
        (Some("library-fetch"),4)=>fetch_library(&args[1],&args[2],p(3)),
        (Some("pin-rigs"),6)=>{
            let mut s=load(p(1))?;
            let rev=args[2].parse::<u32>().map_err(|_|"expected numeric revision")?;
            if s.revision!=rev{return Err("stale revision".into());}
            if !s.objects.values().any(Object::is_actor){return Err("no actors to pin".into());}
            s.rig_sha256=Some([rig_digest(p(3))?,rig_digest(p(4))?]);
            s.revision=s.revision.checked_add(1).ok_or("revision overflow")?;
            save_new(p(5),&json(&s)?)
        }
        (Some("render-scene"),5)=>{let s=load(p(1))?;s.render_scene(p(2),p(3),p(4))}
        (Some("summary"),2)=>{let s=load(p(1))?;println!("rev={} catalog={} camera={}x{} catalog_sha256={:?} rig_sha256={:?}",s.revision,s.catalog,s.camera.width,s.camera.height,s.catalog_sha256,s.rig_sha256);for (k,o) in s.objects{println!("{k} {} pos={:?} scale={:?} yaw={} seed={} pose={} look={:?} lean={}",o.asset_id,o.pos,o.scale,o.yaw,o.seed,o.frame,o.look,o.lean);}for(k,v)in s.layers{println!("layer {k} {} {:?} order={}",v.shape,v.rect,v.order);}Ok(())}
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
    #[test]fn actors_are_transactional(){
        let c=catalog().unwrap();
        let a=patch(&Scene::new(&c),&c,r#"add("human.f01","f1",0,0,0);look("f1",1,0,1);pose("f1",3);add("mnt.ridge01","mount1",0,4,0)"#).unwrap();
        let b=patch(&a,&c,r#"scale("mount*",1,1,.5)"#).unwrap();
        assert_eq!(a.objects["f1"],b.objects["f1"]);assert_eq!(a.camera,b.camera);
        assert!(patch(&a,&c,r#"scale("f1",1,1,2)"#).is_err());
        assert!(patch(&a,&c,r#"pose("f1",99)"#).is_err());
        assert!(!a.source().contains("f1"));
    }
    #[test]fn screen_layers_are_separate_and_bounded(){
        let c=catalog().unwrap();
        let a=patch(&Scene::new(&c),&c,r#"box("base",1,1,1);layer("paper","rect",0,0,1,1,.9,.8,.7,1,-1)"#).unwrap();
        let b=patch(&a,&c,r#"layer("sun","ellipse",.2,.2,.3,.2,1,.5,.2,.5,1)"#).unwrap();
        assert_eq!(a.camera,b.camera);assert_eq!(a.objects,b.objects);assert_eq!(a.source(),b.source());
        assert!(patch(&a,&c,r#"layer("bad","rect",0,0,2,1,1,1,1,1,0)"#).is_err());
        assert!(patch(&a,&c,r#"layer("base","rect",0,0,1,1,1,1,1,1,0)"#).is_err());
        assert!(patch(&b,&c,r#"unlayer("sun")"#).unwrap().layers.len()==1);
    }
    #[test]fn svg_layers_are_safe_and_transactional(){
        let c=catalog().unwrap();
        let a=patch(&Scene::new(&c),&c,r#"box("base",1,1,1)"#).unwrap();
        let b=patch(&a,&c,r##"svg_layer("leaf",[[<svg viewBox="0 0 100 100"><path d="M 10 90 L 50 10 L 90 90 Z" fill="#476c58"/></svg>]],.1,.1,.2,.1,2)"##).unwrap();
        assert_eq!(a.objects,b.objects);assert_eq!(a.camera,b.camera);
        assert!(patch(&a,&c,r#"svg_layer("bad",[[<svg viewBox="0 0 100 100"><image href="file:///etc/passwd"/></svg>]],0,0,1,1,0)"#).is_err());
        assert_eq!(patch(&b,&c,r#"unlayer("leaf")"#).unwrap().layers.len(),0);
    }
    #[test]fn cards_follow_saved_camera_only_when_requested(){
        let c=catalog().unwrap();
        let a=patch(&Scene::new(&c),&c,r#"add("plane.01","panel",0,0,0);add("billboard.01","card",0,1,0);cam(0,-5,2,0,0,1,5)"#).unwrap();
        let b=patch(&a,&c,r#"cam(5,0,2,0,0,1,5)"#).unwrap();
        assert_eq!(a.objects,b.objects);
        assert_eq!(card_obj(&a.objects["panel"],&a.camera),card_obj(&b.objects["panel"],&b.camera));
        assert_ne!(card_obj(&a.objects["card"],&a.camera),card_obj(&b.objects["card"],&b.camera));
        assert!(patch(&a,&c,r#"scale("card",1,10,1)"#).is_err());
    }
    #[test]fn catalog_pins_and_legacy_migration(){
        let c=catalog().unwrap();let a=patch(&Scene::new(&c),&c,r#"add("mnt.01","m1",0,0,0)"#).unwrap();
        let mut changed=c.clone();changed.digest="0".repeat(64);
        assert!(patch(&a,&changed,"").is_err());
        let mut legacy=a.clone();legacy.catalog_sha256=None;
        let migrated=patch(&legacy,&c,"").unwrap();
        assert_eq!(migrated.catalog_sha256,Some(c.digest.clone()));
        changed.assets.get_mut("mnt.01").unwrap().size[2]=99.;
        assert!(patch(&legacy,&changed,"").is_err());
        assert!(checked_catalog(include_str!("../library/manifest.json"),"{}").is_err());
    }
    #[test]fn github_revision_is_strict(){
        assert!(github_revision("727da6508219091b7bff2ca4e41b28673e57577c"));
        for v in ["main","../main","https://example.org","727DA6508219091b7bff2ca4e41b28673e57577c","727da6508219091b7bff2ca4e41b28673e57577c/"]{assert!(!github_revision(v));}
    }
    #[test]fn deterministic_source(){let c=catalog().unwrap();let code=r#"for i=1,3 do add("mnt.01","m"..i,i*2,4,0) end"#;
        let a=patch(&Scene::new(&c),&c,code).unwrap();let b=patch(&Scene::new(&c),&c,code).unwrap();assert_eq!(a,b);assert_eq!(a.source(),b.source());}
}
