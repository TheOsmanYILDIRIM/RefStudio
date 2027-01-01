//! Native BoneDry rig adapter. Trusted .bd inputs, separate from sandboxed Lua.
use std::{fs,path::Path};
use crate::{run,png_size};
pub fn rig(input:&Path,dir:&Path)->Result<(),String>{
    if input.extension().and_then(|s|s.to_str())!=Some("bd"){return Err("expected .bd input".into());}
    if fs::metadata(input).map_err(|e|e.to_string())?.len()>2_000_000{return Err("rig source too large".into());}
    fs::create_dir(dir).map_err(|e|e.to_string())?;
    // BoneDry resolves relative export paths against the source directory.
    let dir=fs::canonicalize(dir).map_err(|e|e.to_string())?;
    let input=fs::canonicalize(input).map_err(|e|e.to_string())?;
    let glb=dir.join("rig.glb");
    let png=dir.join("motion.png");
    run("bonedry",&[Path::new("eval"),Path::new("--strict"),Path::new("--out"),&glb,Path::new("--out"),&png,&input])?;
    let bytes=fs::read(&glb).map_err(|e|e.to_string())?;
    if bytes.len()<20||&bytes[..4]!=b"glTF"{return Err("invalid GLB output".into());}
    let (w,h)=png_size(&png).map_err(|e|e.to_string())?;
    println!("rig {} bytes, motion sheet {w}x{h}",bytes.len());
    Ok(())
}
