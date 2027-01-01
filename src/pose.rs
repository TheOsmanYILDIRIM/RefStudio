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
        if !(1..=2048).contains(&c.width)||!(1..=2048).contains(&c.height){return Err("camera dimensions outside native render range".into())}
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
