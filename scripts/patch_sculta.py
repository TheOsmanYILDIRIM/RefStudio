"""Apply the bounded RefStudio camera extensions to the pinned Sculta checkout.
Fails closed if the expected source differs. No replacement rasterizer.
"""
from pathlib import Path
import sys
root=Path(sys.argv[1])
def replace(path,old,new):
    p=root/path
    s=p.read_text()
    if s.count(old)!=1:
        raise RuntimeError(f"{path}: expected exactly one patch anchor")
    p.write_text(s.replace(old,new,1))
cam="crates/sculta-core/src/render/camera.rs"
render="crates/sculta-core/src/render.rs"
replace(cam,
    'if !(1..=2048).contains(&camera.width) || !(1..=2048).contains(&camera.height) {\n            return Err("camera width and height must each be in 1..=2048".into());',
    'if !(1..=4096).contains(&camera.width) || !(1..=4096).contains(&camera.height) || camera.width.saturating_mul(camera.height)>8_500_000 {\n            return Err("camera dimensions must be 1..=4096 and at most 8.5M pixels".into());')
replace(cam,'    pub fn buffer_depth(&self, d: f64) -> f64 {',
'''    pub(super) fn refstudio_linear_depth(&self, z: f32) -> f64 {
        let v = f64::from(z) * self.depth_span + self.depth_origin;
        if self.perspective { -1.0 / v } else { v }
    }
    pub fn buffer_depth(&self, d: f64) -> f64 {''')
replace(render,
'''        &[("", frame.axes, vp)], PreviewOptions::default(), Some(&frame), format)''',
'''        &[("", frame.axes, vp)], PreviewOptions {
            transparent: std::env::var("REFSTUDIO_CAMERA_PASS").as_deref() == Ok("alpha"),
            ..PreviewOptions::default()
        }, Some(&frame), format)''')
replace(render,
'''        match format {
            PreviewFormat::Png => Ok(encode_png(&fb)),''',
'''        // RefStudio technical passes share this renderer's actual depth test and camera.
        // The exported depth is opaque-surface view-plane distance in scene metres.
        if let Some(frame) = frame {
            let pass = std::env::var("REFSTUDIO_CAMERA_PASS").unwrap_or_default();
            if pass == "depth" || pass == "mask" {
                let mut data = Framebuffer::empty();
                data.w = width;
                data.h = height;
                data.dirty_overflow = true;
                let count = width * height;
                data.rgb.resize(count * 3, 0);
                if fb.zbuf.len() < count { return Err("missing camera depth buffer".into()); }
                let mut lo = f64::INFINITY;
                let mut hi = f64::NEG_INFINITY;
                if pass == "depth" {
                    for &z in &fb.zbuf[..count] {
                        if z < 2.0 {
                            let d = frame.refstudio_linear_depth(z);
                            if d.is_finite() { lo = lo.min(d); hi = hi.max(d); }
                        }
                    }
                    if !lo.is_finite() || !hi.is_finite() { return Err("no finite visible depth".into()); }
                }
                let mut raw = Vec::new();
                if pass == "depth" { raw.reserve(count * 4); }
                for (i, &z) in fb.zbuf[..count].iter().enumerate() {
                    let hit = z < 2.0;
                    let d = if hit { frame.refstudio_linear_depth(z) } else { f64::NAN };
                    let c = if pass == "mask" { if hit {255} else {0} }
                        else if hit && d.is_finite() {
                            // Reserve black for background, near white, far dark.
                            (1.0 + 254.0 * (1.0-(d-lo)/(hi-lo).max(1e-12)).clamp(0.0,1.0)).round() as u8
                        } else {0};
                    data.rgb[i*3..i*3+3].fill(c);
                    if pass == "depth" { raw.extend_from_slice(&(d as f32).to_le_bytes()); }
                }
                if pass == "depth" {
                    let path = std::env::var_os("REFSTUDIO_DEPTH_RAW").ok_or("missing depth output path")?;
                    std::fs::write(path, raw).map_err(|e|e.to_string())?;
                    let path = std::env::var_os("REFSTUDIO_DEPTH_META").ok_or("missing depth metadata path")?;
                    let meta = format!(r#"{{"width":{},"height":{},"visible_min_m":{},"visible_max_m":{},"encoding":"row-major little-endian float32 metres; NaN background; PNG near white far dark"}}"#,width,height,lo,hi);
                    std::fs::write(path, meta).map_err(|e|e.to_string())?;
                }
                return Ok(encode_png(&data));
            }
        }
        match format {
            PreviewFormat::Png => Ok(encode_png(&fb)),''')
print("RefStudio bounded camera/depth/mask extension applied")

# Extra technical camera passes. Reuse the same raster coverage/depth and bypass shading.
replace(render, '    flags: u32,\n}\n\nimpl TriGeom {',
                '    flags: u32,\n    refstudio_id: u32,\n}\n\nimpl TriGeom {')
p=root/render
s=p.read_text()
# All three triangle construction sites are tied to the current source face.
import re
s,n=re.subn(r'(geoms\.push\(TriGeom \{\n)(\s*)(face_n: n,)',r'\1\2refstudio_id: f.op_id,\n\2\3',s)
if n!=3: raise RuntimeError(f"expected 3 triangle constructors, got {n}")
p.write_text(s)
replace(render,
'''                let depths = blend::depths(mesh, &blend_faces, &proj_verts);
                let mut translucent_indices = Vec::new();''',
'''                let technical_pass = if frame.is_some() { std::env::var("REFSTUDIO_CAMERA_PASS").unwrap_or_default() } else { String::new() };
                let technical = technical_pass == "normal" || technical_pass == "object-id";
                let depths = blend::depths(mesh, &blend_faces, &proj_verts);
                let mut translucent_indices = Vec::new();''')
replace(render,
'''                        if g.is_section_cap() {
                            fb.raster_tri_hatched(p0, p1, p2, [238, 146, 108], [72, 38, 30], vp);''',
'''                        if technical {
                            let rgb = if technical_pass == "normal" {
                                let n = (g.face_n * flip).normalized();
                                [n.dot(cam.right), n.dot(cam.up), n.dot(-cam.fwd)]
                                    .map(|v| ((v.clamp(-1.0, 1.0) * 0.5 + 0.5) * 255.0).round() as u8)
                            } else {
                                [(g.refstudio_id & 255) as u8, ((g.refstudio_id >> 8) & 255) as u8, ((g.refstudio_id >> 16) & 255) as u8]
                            };
                            fb.raster_tri_lazy(p0, p1, p2, vp, &mut || rgb);
                        } else if g.is_section_cap() {
                            fb.raster_tri_hatched(p0, p1, p2, [238, 146, 108], [72, 38, 30], vp);''')
replace(render,
'''                fb.record_dirty(ssao_vp.0, ssao_vp.1, ssao_vp.2, ssao_vp.3);
                if options.transparent {''',
'''                if technical {
                    // Before feature edges, AO, translucency and labels: exact opaque samples.
                    let mut data = Framebuffer::empty();
                    data.w = width;
                    data.h = height;
                    data.dirty_overflow = true;
                    data.rgb.resize(width * height * 3, 0);
                    for i in 0..width*height {
                        if fb.zbuf[i] < 2.0 {
                            data.rgb[i*3..i*3+3].copy_from_slice(&fb.rgb[i*3..i*3+3]);
                        }
                    }
                    return Ok(encode_png(&data));
                }
                fb.record_dirty(ssao_vp.0, ssao_vp.1, ssao_vp.2, ssao_vp.3);
                if options.transparent {''')
# Part names are assigned to faces only in the object-ID camera render. Never mutate the original scene.
scene="crates/sculta-core/src/scene.rs"
replace(scene,
'''    /// Combine all named parts and instances into an independent, editable mesh.
    pub fn merged_scene_mesh''',
'''    /// RefStudio opaque part-ID camera pass, with an explicit RGB/name mapping.
    pub fn refstudio_id_mesh(&self) -> Result<PolyMesh, SceneError> {
        self.require_unperturbed_session()?;
        let mut mesh = PolyMesh::new();
        let mut table = Vec::new();
        for (i,node) in self.placed_nodes().enumerate() {
            if i >= 0xffffff { return Err(SceneError::OpFailed("too many ID parts".into())); }
            let code = (((i+1) as u64 * 0x9e3779) & 0xffffff) as u32;
            let start = mesh.faces.len();
            mesh.append_mesh(&node.world_mesh());
            for face in &mut mesh.faces[start..] { face.op_id = code; }
            table.push(serde_json::json!({"name":node.name,"group":node.group,"rgb":[code & 255,(code >> 8)&255,(code>>16)&255]}));
        }
        if mesh.faces.is_empty() { return Err(SceneError::EmptyScene); }
        let path = std::env::var_os("REFSTUDIO_ID_META").ok_or_else(||SceneError::OpFailed("missing ID map path".into()))?;
        let data = serde_json::to_vec_pretty(&serde_json::json!({"background":[0,0,0],"parts":table})).map_err(|e|SceneError::OpFailed(e.to_string()))?;
        std::fs::write(path,data).map_err(|e|SceneError::OpFailed(e.to_string()))?;
        Ok(mesh)
    }

    /// Combine all named parts and instances into an independent, editable mesh.
    pub fn merged_scene_mesh''')
replace("crates/sculta-cli/src/main.rs",
'''                        let mesh = if export_scene { scene.scene_mesh_view() } else { scene.mesh_view(None) }
                            .unwrap_or_else(|e| fail_output(format!("render failed: {e}")));''',
'''                        let mesh = if std::env::var("REFSTUDIO_CAMERA_PASS").as_deref() == Ok("object-id") {
                            if !export_scene { fail_output("object-id needs --scene".into()); }
                            scene.refstudio_id_mesh().map(std::borrow::Cow::Owned)
                        } else if export_scene { scene.scene_mesh_view() } else { scene.mesh_view(None) }
                            .unwrap_or_else(|e| fail_output(format!("render failed: {e}")));''')
print("RefStudio normal and part-ID camera extensions applied")
