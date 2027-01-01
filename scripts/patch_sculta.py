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
                    let meta = format!("{{\"width\":{},\"height\":{},\"visible_min_m\":{},\"visible_max_m\":{},\"encoding\":\"row-major little-endian float32 metres; NaN background; PNG near white far dark\"}}\n",width,height,lo,hi);
                    std::fs::write(path, meta).map_err(|e|e.to_string())?;
                }
                return Ok(encode_png(&data));
            }
        }
        match format {
            PreviewFormat::Png => Ok(encode_png(&fb)),''')
print("RefStudio bounded camera/depth/mask extension applied")
