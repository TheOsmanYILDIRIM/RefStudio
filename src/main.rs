mod scene;
mod terrain;
mod vector;
mod rig;
mod pose;
mod passes;
mod svg_layer;
use std::{env, fs, io, path::{Path, PathBuf}, process::{Command, ExitCode}};

fn engine(name: &str) -> PathBuf {
    let key = format!("REFSTUDIO_{}", name.to_ascii_uppercase());
    if let Some(p) = env::var_os(key) { return p.into(); }
    if let Ok(exe) = env::current_exe() {
        let sibling = exe.with_file_name(format!("{name}{}", env::consts::EXE_SUFFIX));
        if sibling.is_file() { return sibling; }
    }
    PathBuf::from(name)
}
fn run(name: &str, args: &[&Path]) -> Result<(), String> {
    let path = engine(name);
    let status = Command::new(&path).args(args).status()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !status.success() { return Err(format!("{name} exited {status}")); }
    Ok(())
}
// Sculta resolves asset paths relative to the process working directory.
// Resolve the scene and all CLI paths against the caller before changing cwd.
fn run_scene(scene:&Path, args:&[&Path])->Result<(),String> {
    run_scene_pass(scene,args,None,None)
}
fn run_scene_pass(scene:&Path,args:&[&Path],pass:Option<&str>,depth_dir:Option<&Path>)->Result<(),String>{
    let scene=fs::canonicalize(scene).map_err(|e|e.to_string())?;
    let cwd=env::current_dir().map_err(|e|e.to_string())?;
    let mut argv=Vec::new();
    let mut path_arg=false;
    for arg in args {
        let p=if path_arg {cwd.join(arg)} else {arg.to_path_buf()};
        path_arg=*arg==Path::new("--camera")||*arg==Path::new("--out");
        argv.push(p);
    }
    let exe=engine("sculta");
    let exe=if exe.components().count()>1 && exe.is_relative(){cwd.join(exe)}else{exe};
    let mut cmd=Command::new(&exe);
    cmd.args(argv).arg(&scene).current_dir(scene.parent().ok_or("no scene directory")?);
    for key in ["REFSTUDIO_CAMERA_PASS","REFSTUDIO_DEPTH_RAW","REFSTUDIO_DEPTH_META","REFSTUDIO_ID_META"]{cmd.env_remove(key);}
    if let Some(p)=pass{cmd.env("REFSTUDIO_CAMERA_PASS",p);}
    if let Some(d)=depth_dir{cmd.env("REFSTUDIO_DEPTH_RAW",d.join("depth.f32le"));cmd.env("REFSTUDIO_DEPTH_META",d.join("depth.json"));cmd.env("REFSTUDIO_ID_META",d.join("object-id.json"));}
    let status=cmd.status().map_err(|e|e.to_string())?;
    if status.success(){Ok(())}else{Err(format!("sculta exited {status}"))}
}
fn render(scene: &Path, camera: &Path, output: &Path) -> Result<(), String> {
    run_scene(scene, &[Path::new("render"), Path::new("--scene"), Path::new("--camera"), camera, Path::new("--out"), output])?;
    let (w,h) = png_size(output).map_err(|e| format!("{}: {e}", output.display()))?;
    println!("rendered {w}x{h} {}", output.display());
    Ok(())
}
fn png_size(path: &Path) -> io::Result<(u32,u32)> {
    use std::io::Read;
    let mut header = [0; 24];
    fs::File::open(path)?.read_exact(&mut header)?;
    png_header(&header).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid PNG header"))
}
fn png_header(b: &[u8]) -> Option<(u32,u32)> {
    if b.len() < 24 || &b[..8] != b"\x89PNG\r\n\x1a\n" || &b[12..16] != b"IHDR" { return None; }
    let w = u32::from_be_bytes(b[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(b[20..24].try_into().ok()?);
    (w > 0 && h > 0).then_some((w,h))
}
fn export(scene: &Path, output: &Path) -> Result<(), String> {
    run_scene(scene, &[Path::new("eval"), Path::new("--scene"), Path::new("--out"), output])
}
fn execute(args: &[String]) -> Result<(), String> {
    let p = |i: usize| Path::new(&args[i]);
    match args.first().map(String::as_str) {
        Some("render") if args.len() == 4 => render(p(1),p(2),p(3)),
        Some("export") if args.len() == 3 => export(p(1),p(2)),
        Some("inspect") if args.len() == 2 => run_scene(p(1), &[Path::new("eval"), Path::new("--scene"), Path::new("--json")]),
        Some("views") if args.len() == 3 => {
            fs::create_dir_all(p(2)).map_err(|e| e.to_string())?;
            for view in ["front","right","top","iso"] {
                let out=p(2).join(format!("{view}.png"));
                run_scene(p(1), &[Path::new("render"), Path::new("--scene"), Path::new("--view"), Path::new(view), Path::new("--size"), Path::new("640"), Path::new("--out"), &out])?;
                png_size(&out).map_err(|e| e.to_string())?;
            }
            Ok(())
        },
        Some("jolt") if args.len() == 3 => {
            run("jolteon", &[Path::new("eval"),p(1),Path::new("--backend"),Path::new("cpu"),Path::new("--out"),p(2)])?;
            png_size(p(2)).map_err(|e| e.to_string())?; Ok(())
        },
        Some("new" | "patch" | "emit" | "summary" | "catalog" | "render-scene" | "library-check" | "library-install" | "library-fetch" | "pin-rigs") => scene::command(args),
        Some("draw") if args.len() == 3 => vector::draw(p(1),p(2)),
        Some("rig") if args.len() == 3 => rig::rig(p(1),p(2)),
        Some("pose") if args.len() == 5 => pose::pose(p(1),p(2),args[3].parse().map_err(|_|"invalid frame index")?,p(4)),
        Some("passes") if args.len() == 4 => passes::render(p(1),p(2),p(3)),
        Some("ensemble") if args.len() == 6 => pose::ensemble(p(1),p(2),p(3),p(4),p(5)),
        Some("doctor") if args.len() == 1 => {
            run("sculta", &[Path::new("--version")])?;
            run("jolteon", &[Path::new("--help")])?;
            run("clipen", &[Path::new("--help")])?;
            run("bonedry", &[Path::new("--help")])
        },
        None | Some("--help") | Some("help") => { println!("ref 0.1.0 — bootstrap\nref render SCENE.sculta CAMERA.json OUT.png\nref views SCENE.sculta OUTDIR\nref export SCENE.sculta OUT.glb\nref inspect SCENE.sculta\nref jolt SCENE.jolt OUT.png\nref doctor\nref new SCRIPT.lua OUT.json\nref patch IN.json EXPECTED_REV SCRIPT.lua OUT.json\nref emit IN.json OUT.sculta CAMERA.json\nref summary IN.json\nref catalog [ID]\nref draw INPUT.svg|INPUT.clipen NEW_OUTDIR\nref rig INPUT.bd NEW_OUTDIR\nref pose RIG.glb CAMERA.json FRAME NEW_OUTDIR\nref passes SCENE.sculta CAMERA.json NEW_OUTDIR\nref ensemble SPEC.json HUMAN.glb BEAST.glb CAMERA.json NEW_OUTDIR\nref render-scene SNAPSHOT.json HUMAN.glb BEAST.glb NEW_OUTDIR\nref library-check DIR TRUSTED_MANIFEST_SHA256\nref library-install DIR TRUSTED_MANIFEST_SHA256 CACHE_DIR\nref library-fetch GIT_COMMIT TRUSTED_MANIFEST_SHA256 CACHE_DIR\nref pin-rigs SNAPSHOT.json EXPECTED_REV HUMAN.glb BEAST.glb OUT.json"); Ok(()) },
        _ => Err("invalid arguments; run ref --help".into())
    }
}
fn main() -> ExitCode {
    match execute(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(())=>ExitCode::SUCCESS, Err(e)=>{eprintln!("ref: {e}");ExitCode::FAILURE}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn header_checks_dimensions() {
        let mut b = *b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR\x00\x00\x02\x1c\x00\x00\x04\xb0";
        assert_eq!(png_header(&b), Some((540,1200)));
        b[0]=0;
        assert_eq!(png_header(&b),None);
        assert_eq!(png_header(&b[..8]),None);
    }
    #[test] fn bad_arguments_fail() { assert!(execute(&["render".into()]).is_err()); }
}
