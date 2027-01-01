//! BoneDry 0.2 GLB animation sample -> Sculta camera projection -> Clipen raster.
use serde::Deserialize;
use serde_json::{Value,json};
use std::{collections::BTreeMap,fmt::Write,fs,path::Path};
type R<T>=Result<T,String>;
type V=[f64;3];
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn dot(a:V,b:V)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn norm(a:V)->R<V>{let n=dot(a,a).sqrt();if !n.is_finite()||n<1e-9{return Err("degenerate vector".into())}Ok(a.map(|v|v/n))}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Camera{eye:V,target:V,up:V,width:u32,height:u32,ortho_height:Option<f64>,fov_y_degrees:Option<f64>}
struct Projection{eye:V,right:V,up:V,fwd:V,w:u32,h:u32,scale:f64,perspective:bool,near:f64}
impl Projection{
    fn new(c:Camera)->R<Self>{
        if !(1..=4096).contains(&c.width)||!(1..=4096).contains(&c.height)||c.width as u64*c.height as u64>8_500_000{return Err("camera dimensions outside native render range".into())}
        let d=sub(c.target,c.eye);let fwd=norm(d)?;let right=norm(cross(fwd,c.up))?;let up=cross(right,fwd);
        let (scale,perspective)=match(c.ortho_height,c.fov_y_degrees){
            (Some(h),None) if h.is_finite()&&h>0.0=>(c.height as f64/h,false),
            (None,Some(a)) if a>0.&&a<180.=>(c.height as f64*0.5/(a.to_radians()*0.5).tan(),true),
            _=>return Err("invalid camera projection".into())
        };
        Ok(Self{eye:c.eye,right,up,fwd,w:c.width,h:c.height,scale,perspective,near:dot(d,d).sqrt()*1e-4})
    }
    fn project(&self,p:V)->Option<V>{
        let d=sub(p,self.eye);let z=dot(d,self.fwd);
        if z<self.near||!z.is_finite(){return None}
        let s=if self.perspective{self.scale/z}else{self.scale};
        let x=self.w as f64*0.5+dot(d,self.right)*s;
        let y=self.h as f64*0.5-dot(d,self.up)*s;
        if !x.is_finite()||!y.is_finite()||x<0.||y<0.||x>=self.w as f64||y>=self.h as f64{return None}
        Some([x,y,z])
    }
}
fn uint(v:&Value)->R<usize>{v.as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("invalid GLB integer".into())}
fn le(b:&[u8],i:usize)->R<usize>{Ok(u32::from_le_bytes(b.get(i..i.checked_add(4).ok_or("offset overflow")?).ok_or("short GLB")?.try_into().unwrap()) as usize)}
fn glb(bytes:&[u8])->R<(Value,&[u8])>{
    if bytes.get(..4)!=Some(b"glTF")||le(bytes,4)?!=2||le(bytes,8)?!=bytes.len(){return Err("invalid GLB header".into())}
    let end=20usize.checked_add(le(bytes,12)?).ok_or("GLB overflow")?;
    if le(bytes,16)?!=0x4e4f534a||le(bytes,end.checked_add(4).ok_or("GLB overflow")?)?!=0x004e4942{return Err("expected GLB JSON/BIN chunks".into())}
    let j:Value=serde_json::from_slice(bytes.get(20..end).ok_or("short JSON")?).map_err(|e|e.to_string())?;
    let start=end.checked_add(8).ok_or("GLB overflow")?;
    let stop=start.checked_add(le(bytes,end)?).ok_or("GLB overflow")?;
    let bin=bytes.get(start..stop).ok_or("short BIN")?;
    if j["asset"]["generator"].as_str()!=Some("BoneDry 0.2.0"){return Err("only pinned BoneDry GLB export supported".into())}
    Ok((j,bin))
}
fn sample(j:&Value,bin:&[u8],a:usize,frame:usize,kind:&str,n:usize)->R<Vec<f64>>{
    let a=&j["accessors"][a];
    if a["componentType"].as_u64()!=Some(5126)||a["type"].as_str()!=Some(kind)||a.get("sparse").is_some()||frame>=uint(&a["count"])?{return Err("unsupported animation accessor or frame".into())}
    let v=&j["bufferViews"][uint(&a["bufferView"])?];
    if v["buffer"].as_u64()!=Some(0){return Err("external GLB buffer".into())}
    let base=v["byteOffset"].as_u64().unwrap_or(0) as usize;
    let off=a["byteOffset"].as_u64().unwrap_or(0) as usize;
    let stride=v["byteStride"].as_u64().unwrap_or((n*4) as u64) as usize;
    let local=off.checked_add(frame.checked_mul(stride).ok_or("offset overflow")?).ok_or("offset overflow")?;
    let end=local.checked_add(n*4).ok_or("offset overflow")?;
    if end>uint(&v["byteLength"])?||stride<n*4{return Err("animation accessor outside view".into())}
    let start=base.checked_add(local).ok_or("offset overflow")?;
    let stop=start.checked_add(n*4).ok_or("offset overflow")?;
    let b=bin.get(start..stop).ok_or("animation accessor outside BIN")?;
    let values:Vec<f64>=b.chunks_exact(4).map(|x|f32::from_le_bytes(x.try_into().unwrap()) as f64).collect();
    if values.iter().any(|x|!x.is_finite()){return Err("nonfinite sample".into())}
    Ok(values)
}
#[derive(Clone)]
struct Joint{world:V,parent:Option<String>}
fn joints(bytes:&[u8],frame:usize)->R<(BTreeMap<String,Joint>,f64)>{
    let (j,bin)=glb(bytes)?;
    let nodes=j["nodes"].as_array().ok_or("missing nodes")?;
    let root=nodes.first().ok_or("missing root")?;
    // Pinned exporter uses a flat, identity root and world-space node tracks.
    if ["translation","rotation","matrix","scale"].iter().any(|k|root.get(k).is_some()){return Err("non-identity rig root".into())}
    let children=root["children"].as_array().ok_or("missing flat rig children")?;
    let anim=&j["animations"][0];
    let channels=anim["channels"].as_array().ok_or("missing animation")?;
    let mut out=BTreeMap::new();let mut time=None;
    for c in channels{
        if c["target"]["path"]!="translation"{continue}
        let index=uint(&c["target"]["node"])?;
        if !children.iter().any(|v|v.as_u64()==Some(index as u64)){return Err("unsupported nested joint".into())}
        let node=nodes.get(index).ok_or("missing joint node")?;
        if node.get("children").is_some(){return Err("unsupported nested joint".into())}
        let name=node["name"].as_str().ok_or("unnamed joint")?;
        let s=&anim["samplers"][uint(&c["sampler"])?];
        let t=sample(&j,bin,uint(&s["input"])?,frame,"SCALAR",1)?[0];
        if time.is_some_and(|a:f64|(a-t).abs()>1e-6){return Err("nonuniform track sample times".into())}time=Some(t);
        let p=sample(&j,bin,uint(&s["output"])?,frame,"VEC3",3)?;
        // BoneDry exports Y-up glTF: convert to Sculta Z-up.
        if out.insert(name.to_string(),Joint{world:[p[0],-p[2],p[1]],parent:node["extras"]["bonedry_parent"].as_str().map(str::to_owned)}).is_some(){return Err("duplicate joint name".into())}
    }
    if out.is_empty()||out.len()>512{return Err("invalid joint count".into())}
    Ok((out,time.ok_or("no samples")?))
}
// BODY_25 indices: only real landmarks, no fabricated nose, wrists or toes.
const BODY:[(usize,&str);10]=[(2,"upper_arm_R"),(3,"forearm_R"),(5,"upper_arm_L"),(6,"forearm_L"),(9,"thigh_R"),(10,"shin_R"),(11,"foot_R"),(12,"thigh_L"),(13,"shin_L"),(14,"foot_L")];
pub fn pose(input:&Path,cam:&Path,frame:usize,dir:&Path)->R<()>{
    if fs::metadata(input).map_err(|e|e.to_string())?.len()>32_000_000||fs::metadata(cam).map_err(|e|e.to_string())?.len()>64_000{return Err("input too large".into())}
    let b=fs::read(input).map_err(|e|e.to_string())?;
    let c:Camera=serde_json::from_slice(&fs::read(cam).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let p=Projection::new(c)?;
    let (js,t)=joints(&b,frame)?;
    let points:BTreeMap<_,_>=js.iter().map(|(n,j)|(n.clone(),p.project(j.world))).collect();
    let mut body=vec![0.0;75];
    let human=BODY.iter().all(|(_,n)|js.contains_key(*n))&&js.contains_key("pelvis");
    let mut set=|i:usize,v:Option<V>|{if let Some(v)=v{body[i*3]=v[0];body[i*3+1]=v[1];body[i*3+2]=1.0;}};
    if human{
        for (i,n) in BODY{set(i,points[n]);}
        let a=js["upper_arm_L"].world;let b=js["upper_arm_R"].world;
        set(1,p.project(std::array::from_fn(|i|(a[i]+b[i])*0.5)));
        set(8,points["pelvis"]);
    }
    let mut dsl=format!("artboard(w={},h={},units=\"px\",bg=\"#000000\");\n",p.w,p.h);
    let stroke=(p.h as f64/300.).max(1.);let radius=stroke*0.85;
    // Full named joint graph (including animal links); separate partial BODY_25 JSON.
    for (i,(n,j)) in js.iter().enumerate(){
        if let Some(a)=points[n]{
            if let Some(b)=j.parent.as_ref().and_then(|s|points.get(s)).copied().flatten(){
                let col=if n.ends_with("_L"){"#00d6ff"}else if n.ends_with("_R"){"#ff7755"}else{"#ffd84c"};
                if (a[0]-b[0]).hypot(a[1]-b[1])>0.01{
                    writeln!(dsl,"l{i} = line(({:.4},{:.4}),({:.4},{:.4})) | stroke(\"{col}\",width={stroke:.4});",a[0],a[1],b[0],b[1]).unwrap();
                }
            }
            writeln!(dsl,"j{i} = circle(r={radius:.4},at=({:.4},{:.4})) | fill(\"#ffffff\");",a[0],a[1]).unwrap();
        }
    }
    let records:Vec<_>=js.iter().map(|(n,j)|json!({"name":n,"parent":j.parent,"world_z_up_m":j.world,"pixel_xy_depth_m":points[n]})).collect();
    let people=if human{vec![json!({"pose_keypoints_2d":body,"face_keypoints_2d":[],"hand_left_keypoints_2d":[],"hand_right_keypoints_2d":[]})]}else{vec![]};
    let data=json!({"version":1.3,"people":people,"refstudio":{"width":p.w,"height":p.h,"frame":frame,"time_seconds":t,"visibility":"in-frame only; no occlusion test","mapping":"partial BODY_25; unsupported landmarks confidence 0; neck approximated from shoulders","joints":records}});
    fs::create_dir(dir).map_err(|e|e.to_string())?;
    let source=dir.join("pose.clipen");let png=dir.join("pose.png");let svg=dir.join("pose.svg");
    fs::write(&source,dsl).map_err(|e|e.to_string())?;
    let size=format!("{}x{}",p.w,p.h);
    crate::run("clipen",&[Path::new("eval"),&source,Path::new("--size"),Path::new(&size),Path::new("--png"),&png,Path::new("--svg"),&svg])?;
    if crate::png_size(&png).map_err(|e|e.to_string())?!=(p.w,p.h){return Err("pose image size mismatch".into())}
    fs::write(dir.join("pose.json"),serde_json::to_vec_pretty(&data).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    println!("pose frame {frame} at {t:.3}s, {} joints, {}x{}",js.len(),p.w,p.h);Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn projection_matches_camera(){let p=Projection::new(Camera{eye:[0.,-5.,1.],target:[0.,0.,1.],up:[0.,0.,1.],width:540,height:1200,ortho_height:Some(4.),fov_y_degrees:None}).unwrap();
        assert_eq!(p.project([0.,0.,1.]),Some([270.,600.,5.]));assert_eq!(p.project([0.5,0.,2.]),Some([420.,300.,5.]));assert!(p.project([0.,-6.,1.]).is_none());}
    #[test]fn rejects_truncated_glb(){assert!(glb(b"glTF").is_err());}
}

// A deliberately stylized pose-driven proxy scene. All body anchors originate from
// sampled BoneDry tracks, with explicit artistic pose offsets; no skinning claim.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Actor {
    id:String, kind:String, frame:usize, position:V, yaw:f64, scale:f64, color:V, look:V,
    #[serde(default)] lean:f64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ensemble { actors:Vec<Actor>, props:Vec<Prop> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prop {id:String,position:V,size:V,color:V}
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn mul(a:V,k:f64)->V{a.map(|x|x*k)}
fn center(a:V,b:V)->V{mul(add(a,b),0.5)}
fn vecstr(v:V)->String{format!("{:.6},{:.6},{:.6}",v[0],v[1],v[2])}
fn safe_id(s:&str)->bool{!s.is_empty()&&s.len()<40&&s.as_bytes()[0].is_ascii_alphabetic()&&s.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_')}
fn finite(v:V)->bool{v.iter().all(|x|x.is_finite()&&x.abs()<1000.)}
fn pigment(v:V)->bool{v.iter().all(|x|(0.0..=1.0).contains(x))}
fn ell(s:&mut String,id:&str,p:V,radii:V,yaw:f64,col:V){
    writeln!(s,"{id} = sphere(1,segs=24) | scale({}) | rot(0,0,{yaw:.5}) | move({}) | color({})",vecstr(radii),vecstr(p),vecstr(col)).unwrap();
}
fn link(s:&mut String,id:&str,a:V,b:V,r:f64,col:V){
    let v=sub(b,a);let len=dot(v,v).sqrt();
    if len<1e-6{return}
    let pitch=(v[2]/len).clamp(-1.,1.).acos().to_degrees();
    let yaw=v[1].atan2(v[0]).to_degrees();
    writeln!(s,"{id} = sphere(1,segs=20) | scale({r:.6},{r:.6},{:.6}) | rot(0,{pitch:.6},0) | rot(0,0,{yaw:.6}) | move({}) | color({})",len*0.5+r*0.65,vecstr(center(a,b)),vecstr(col)).unwrap();
}
fn transform_actors(a:&Actor,js:&mut BTreeMap<String,Joint>){
    let yaw=a.yaw.to_radians();let (si,co)=yaw.sin_cos();
    for j in js.values_mut(){
        let [x,y,z]=j.world;
        let x=x+a.lean*(z-0.85).max(0.);
        let z=z-a.lean.abs()*0.30*(z-0.85).max(0.);
        j.world=add(a.position,mul([co*x-si*y,si*x+co*y,z],a.scale));
    }
}
fn character_mesh(s:&mut String,a:&Actor,js:&BTreeMap<String,Joint>)->R<()>{
    let get=|n:&str|js.get(n).map(|j|j.world).ok_or_else(||format!("{} missing {n}",a.id));
    let id=|n:&str|format!("{}_{}",a.id,n);
    let k=a.scale;
    let skin=[0.85,0.68,0.55];let hair=[0.20,0.13,0.08];let lace=[0.90,0.86,0.72];
    let col=a.color;
    let direction=|angle:f64|[angle.to_radians().cos(),angle.to_radians().sin(),0.];
    let pelvis=get("pelvis")?;let chest=get("chest")?;let head=get("head")?;
    let forward=direction(a.yaw);
    let look=sub(a.look,head);let face_yaw=look[1].atan2(look[0]).to_degrees();
    let face=direction(face_yaw);
    if a.kind=="beast" {
        let neck=get("neck")?;
        link(s,&id("neck"),chest,neck,0.24*k,col);
        ell(s,&id("shoulder"),chest,mul([0.35,0.30,0.33],k),a.yaw,col);
        ell(s,&id("body"),center(pelvis,chest),mul([0.52,0.30,0.34],k),a.yaw,col);
        ell(s,&id("head"),head,mul([0.24,0.19,0.22],k),face_yaw,col);
        let muzzle=add(head,add(mul(face,0.23*k),[0.,0.,-0.06*k]));
        ell(s,&id("muzzle"),muzzle,mul([0.24,0.125,0.105],k),face_yaw,col);
        let jaw=add(muzzle,[0.,0.,-0.115*k]);
        ell(s,&id("jaw"),jaw,mul([0.19,0.095,0.035],k),face_yaw,col);
        let side=[-face[1],face[0],0.];
        let ear=add(head,add(mul(face,-0.14*k),mul(side,0.14*k)));
        link(s,&id("ear"),add(ear,[0.,0.,0.10*k]),add(ear,[0.,0.,-0.22*k]),0.075*k,col);
        for sign in [-1.,1.] {
            let eye=add(head,add(mul(side,sign*0.16*k),add(mul(face,0.075*k),[0.,0.,0.055*k])));
            ell(s,&id(if sign<0.{"eye_r"}else{"eye_l"}),eye,mul([0.029,0.029,0.025],k),face_yaw,[0.95,0.95,0.90]);
        }
        for (i,off) in [-0.06,0.015,0.085].iter().enumerate(){
            let tooth=add(muzzle,add(mul(face,*off*k),[0.,0.,-0.095*k]));
            ell(s,&id(&format!("tooth{i}")),tooth,mul([0.014,0.025,0.035],k),face_yaw,lace);
        }
        for pair in ["FL","FR","BL","BR"] {
            let thigh=get(&format!("thigh_{pair}"))?;let shin=get(&format!("shin_{pair}"))?;
            let root=if pair.starts_with('F'){chest}else{pelvis};
            link(s,&id(&format!("leg_{pair}")),root,thigh,0.11*k,col);
            link(s,&id(&format!("shin_{pair}")),thigh,shin,0.075*k,col);
            ell(s,&id(&format!("paw_{pair}")),add(shin,[0.,0.,-0.10*k]),mul([0.10,0.08,0.07],k),a.yaw,col);
        }
        return Ok(())
    }
    link(s,&id("torso"),pelvis,chest,0.16*k,col);
    ell(s,&id("bodice"),chest,mul([0.13,0.205,0.22],k),a.yaw,col);
    link(s,&id("neck"),chest,head,0.065*k,skin);
    let face_center=add(head,[0.,0.,0.085*k]);
    ell(s,&id("face"),face_center,mul([0.115,0.10,0.145],k),face_yaw,skin);
    ell(s,&id("nose"),add(face_center,mul(face,0.108*k)),mul([0.044,0.033,0.040],k),face_yaw,skin);
    ell(s,&id("hair"),add(add(face_center,mul(face,-0.045*k)),[0.,0.,0.075*k]),mul([0.115,0.105,0.095],k),face_yaw,hair);
    ell(s,&id("collar"),add(chest,add(mul(forward,0.10*k),[0.,0.,0.14*k])),mul([0.045,0.14,0.07],k),a.yaw,lace);
    if a.kind=="woman"{
        // Two layered skirt volumes, with room for the sampled stepping feet.
        let hem=add(pelvis,mul(forward,0.045*k));
        writeln!(s,"{} = cone(0.39,0.16,0.92,segs=32) | scale({k:.6},{k:.6},{k:.6}) | rot(0,0,{:.6}) | move({}) | color({})",id("skirt"),a.yaw,vecstr([hem[0],hem[1],pelvis[2]-0.43*k]),vecstr(col)).unwrap();
        ell(s,&id("waist"),pelvis,mul([0.14,0.17,0.13],k),a.yaw,col);
    }
    for side in ["L","R"]{
        let shoulder=get(&format!("upper_arm_{side}"))?;let elbow=get(&format!("forearm_{side}"))?;
        let hand=add(elbow,add(mul(forward,if a.kind=="man"{0.13*k}else{0.10*k}),[0.,0.,-0.18*k]));
        link(s,&id(&format!("upper_{side}")),shoulder,elbow,0.075*k,col);
        link(s,&id(&format!("fore_{side}")),elbow,hand,0.052*k,col);
        ell(s,&id(&format!("hand_{side}")),hand,mul([0.055,0.043,0.068],k),a.yaw,skin);
        let hip=get(&format!("thigh_{side}"))?;let knee=get(&format!("shin_{side}"))?;let ankle=get(&format!("foot_{side}"))?;
        if a.kind=="man" {
            link(s,&id(&format!("thigh_{side}")),hip,knee,0.085*k,col);
            link(s,&id(&format!("shin_{side}")),knee,ankle,0.065*k,col);
        }
        ell(s,&id(&format!("shoe_{side}")),add(ankle,add(mul(forward,0.065*k),[0.,0.,-0.03*k])),mul([0.13,0.062,0.055],k),a.yaw,col);
    }
    if a.kind=="man"{
        let card=add(chest,add(mul(forward,0.13*k),[0.,0.,-0.18*k]));
        writeln!(s,"{} = box(0.045,0.10,0.14) | rot(0,0,{:.6}) | move({}) | color({})",id("cards"),a.yaw,vecstr(card),vecstr(lace)).unwrap();
    }
    Ok(())
}
pub fn ensemble(spec:&Path,human:&Path,beast:&Path,cam:&Path,dir:&Path)->R<()>{
    ensemble_with_geometry(spec,human,beast,cam,dir,None)
}
pub(crate) fn ensemble_with_geometry(spec:&Path,human:&Path,beast:&Path,cam:&Path,dir:&Path,geometry:Option<&str>)->R<()>{
    for (path,limit) in [(spec,64_000),(human,32_000_000),(beast,32_000_000),(cam,64_000)]{
        if fs::metadata(path).map_err(|e|e.to_string())?.len()>limit{return Err("ensemble input too large".into())}
    }
    let spec:Ensemble=serde_json::from_slice(&fs::read(spec).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if spec.actors.is_empty()||spec.actors.len()>16||spec.props.len()>32{return Err("ensemble size limit".into())}
    let h=fs::read(human).map_err(|e|e.to_string())?;let b=fs::read(beast).map_err(|e|e.to_string())?;
    let c:Camera=serde_json::from_slice(&fs::read(cam).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let p=Projection::new(c)?;
    let mut src=String::from("# RefStudio BoneDry pose-driven proxy ensemble; Z-up metres.\n");
    let mut dsl=format!("artboard(w={},h={},units=\"px\",bg=\"#000000\");\n",p.w,p.h);
    let mut people=Vec::new();let mut records=Vec::new();
    let mut names=std::collections::BTreeSet::new();
    let mut counter=0;
    let stroke=(p.h as f64/400.).max(1.0);
    let radius=stroke*2./3.;
    for a in &spec.actors{
        if !safe_id(&a.id)||!names.insert(a.id.clone())||!matches!(a.kind.as_str(),"woman"|"man"|"beast")||!finite(a.position)||!finite(a.look)||!pigment(a.color)||!a.yaw.is_finite()||a.yaw.abs()>360.||!a.lean.is_finite()||a.lean.abs()>1.||!(0.2..=4.).contains(&a.scale){return Err("invalid actor".into())}
        let (mut js,t)=joints(if a.kind=="beast"{&b}else{&h},a.frame)?;
        transform_actors(a,&mut js);
        character_mesh(&mut src,a,&js)?;
        let points:BTreeMap<_,_>=js.iter().map(|(n,j)|(n.clone(),p.project(j.world))).collect();
        let mut body=vec![0.;75];
        let mut set=|i:usize,v:Option<V>|{if let Some(v)=v{body[i*3]=v[0];body[i*3+1]=v[1];body[i*3+2]=1.;}};
        if a.kind!="beast" {
            for (i,n) in BODY {set(i,points[n]);}
            set(1,p.project(center(js["upper_arm_L"].world,js["upper_arm_R"].world)));set(8,points["pelvis"]);
            people.push(json!({"person_id":[people.len()],"pose_keypoints_2d":body,"face_keypoints_2d":[],"hand_left_keypoints_2d":[],"hand_right_keypoints_2d":[]}));
        }
        for (n,j) in &js{
            if a.kind!="beast"&&n.starts_with("tail"){continue}
            if let Some(v)=points[n]{
                let color=if a.kind=="beast"{"#8888ff"}else if n.ends_with("_L"){"#00d6ff"}else if n.ends_with("_R"){"#ff7755"}else{"#ffd84c"};
                if let Some(u)=j.parent.as_ref().and_then(|s|points.get(s)).copied().flatten(){
                    if (v[0]-u[0]).hypot(v[1]-u[1])>0.01{writeln!(dsl,"l{counter} = line(({:.4},{:.4}),({:.4},{:.4})) | stroke(\"{color}\",width={stroke:.4});",v[0],v[1],u[0],u[1]).unwrap();}
                }
                writeln!(dsl,"j{counter} = circle(r={radius:.4},at=({:.4},{:.4})) | fill(\"#ffffff\");",v[0],v[1]).unwrap();counter+=1;
            }
        }
        records.push(json!({"id":a.id,"kind":a.kind,"frame":a.frame,"time_seconds":t,"position":a.position,"yaw":a.yaw,"look":a.look,"joints":js.iter().map(|(n,j)|json!({"name":n,"world_z_up_m":j.world,"pixel_xy_depth_m":points[n],"parent":j.parent})).collect::<Vec<_>>()}));
    }
    for a in &spec.props{
        if !safe_id(&a.id)||!names.insert(a.id.clone())||!finite(a.position)||!finite(a.size)||a.size.iter().any(|v|*v<=0.)||!pigment(a.color){return Err("invalid prop".into())}
        writeln!(src,"{} = box({}) | move({}) | color({})",a.id,vecstr(a.size),vecstr(a.position),vecstr(a.color)).unwrap();
    }
    if let Some(extra)=geometry {src.push_str("\n");src.push_str(extra);}
    else {fs::create_dir(dir).map_err(|e|e.to_string())?;}
    let model=dir.join("scene.sculta");let source=dir.join("pose.clipen");let png=dir.join("pose.png");
    fs::write(&model,src).map_err(|e|e.to_string())?;
    fs::write(&source,dsl).map_err(|e|e.to_string())?;
    fs::write(dir.join("pose.json"),serde_json::to_vec_pretty(&json!({"version":1.3,"people":people,"refstudio":{"width":p.w,"height":p.h,"actors":records,"visibility":"in-frame only; no occlusion; pose-driven proxy geometry, not skinned mesh"}})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let size=format!("{}x{}",p.w,p.h);
    crate::run("clipen",&[Path::new("eval"),&source,Path::new("--size"),Path::new(&size),Path::new("--png"),&png])?;
    if crate::png_size(&png).map_err(|e|e.to_string())?!=(p.w,p.h){return Err("ensemble pose size mismatch".into())}
    crate::render(&model,cam,&dir.join("beauty.png"))?;
    Ok(())
}
