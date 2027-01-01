//! Clipen 2D adapter. Native source files are trusted inputs, unlike sandboxed Lua.
use std::{fs,path::Path};
use crate::{run,png_size};

pub fn draw(input:&Path,dir:&Path)->Result<(),String>{
    let ext=input.extension().and_then(|s|s.to_str()).unwrap_or("");
    if !matches!(ext,"svg"|"clipen"){return Err("expected .svg or .clipen input".into());}
    if fs::metadata(input).map_err(|e|e.to_string())?.len()>2_000_000{return Err("vector source too large".into());}
    // A new directory avoids overwriting any previous export.
    fs::create_dir(dir).map_err(|e|format!("{}: {e}",dir.display()))?;
    let svg=dir.join("drawing.svg");
    let png=dir.join("drawing.png");
    let bridge=dir.join("profile.sculta");
    let audit=dir.join("audit.png");
    let mut args=vec![Path::new(if ext=="svg"{"import"}else{"eval"}),input];
    if ext=="clipen"{args.extend([Path::new("--strict"),Path::new("--size"),Path::new("800x600")]);}
    args.extend([Path::new("--svg"),&svg,Path::new("--png"),&png,Path::new("--forma"),&bridge,Path::new("--audit"),&audit]);
    run("clipen",&args)?;
    for p in [&svg,&bridge]{
        if fs::metadata(p).map_err(|e|e.to_string())?.len()==0{return Err(format!("empty output: {}",p.display()));}
    }
    for p in [&png,&audit]{let (w,h)=png_size(p).map_err(|e|e.to_string())?;println!("{} {w}x{h}",p.display());}
    Ok(())
}
