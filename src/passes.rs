//! Native Sculta camera buffer passes; explicit failure on missing patched engine.
use std::{fs,path::Path};
use serde_json::Value;
pub fn render(scene:&Path,cam:&Path,dir:&Path)->Result<(),String>{
    let camera:Value=serde_json::from_slice(&fs::read(cam).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let w=camera["width"].as_u64().ok_or("missing width")?;
    let h=camera["height"].as_u64().ok_or("missing height")?;
    if w==0||h==0||w>4096||h>4096||w*h>8_500_000{return Err("camera pixel budget exceeded".into())}
    fs::create_dir(dir).map_err(|e|e.to_string())?;
    let dir=fs::canonicalize(dir).map_err(|e|e.to_string())?;
    for (file,pass) in [("beauty.png",None),("alpha.png",Some("alpha")),("mask.png",Some("mask")),("depth.png",Some("depth")),("normal.png",Some("normal")),("object-id.png",Some("object-id"))]{
        let out=dir.join(file);
        crate::run_scene_pass(scene,&[Path::new("render"),Path::new("--scene"),Path::new("--camera"),cam,Path::new("--out"),&out],pass,Some(&dir))?;
        if crate::png_size(&out).map_err(|e|e.to_string())? !=(w as u32,h as u32){return Err("pass dimension mismatch".into())}
    }
    let depth=fs::metadata(dir.join("depth.f32le")).map_err(|e|e.to_string())?;
    if depth.len()!=w*h*4{return Err("raw depth size mismatch".into())}
    let meta:Value=serde_json::from_slice(&fs::read(dir.join("depth.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if meta["width"].as_u64()!=Some(w)||meta["height"].as_u64()!=Some(h){return Err("depth metadata mismatch".into())}
    let ids:Value=serde_json::from_slice(&fs::read(dir.join("object-id.json")).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if ids["parts"].as_array().is_none_or(|a|a.is_empty()){return Err("missing part ID map".into())}
    println!("camera aligned beauty/alpha/opaque mask/linear depth/flat normal/part ID: {w}x{h}");
    Ok(())
}
