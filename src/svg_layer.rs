//! Bounded, self-contained SVG subset for untrusted Lua scene input.
use image::RgbaImage;
type R<T>=Result<T,String>;
fn number(s:&str)->Option<f64>{
    if s.is_empty()||!s.bytes().all(|c|c.is_ascii_digit()||b".-+".contains(&c)){return None}
    s.parse::<f64>().ok().filter(|n|n.is_finite()&&n.abs()<=16384.)
}
fn numbers(s:&str)->Option<Vec<f64>>{
    s.split(|c:char|c.is_ascii_whitespace()||c==',').filter(|x|!x.is_empty()).map(number).collect()
}
fn color(s:&str)->bool{
    s=="none" || (s.starts_with('#')&&matches!(s.len(),4|7|9)&&s[1..].bytes().all(|c|c.is_ascii_hexdigit()))
}
pub fn validate(src:&str)->R<()>{
    if src.len()>16384||!src.is_ascii()||src.contains("<!")||src.contains("<?")||src.contains('&'){
        return Err("SVG must be bounded plain XML without entities, declarations or external references".into());
    }
    let doc=roxmltree::Document::parse(src).map_err(|e|e.to_string())?;
    let root=doc.root_element();
    let ns=root.tag_name().namespace();
    if root.tag_name().name()!="svg"||ns.is_some_and(|s|s!="http://www.w3.org/2000/svg"){return Err("expected SVG root".into());}
    let vb=numbers(root.attribute("viewBox").ok_or("SVG needs viewBox")?).ok_or("bad viewBox")?;
    if vb.len()!=4||!(1.0..=4096.).contains(&vb[2])||!(1.0..=4096.).contains(&vb[3])||!(0.0625..=16.).contains(&(vb[2]/vb[3])){return Err("invalid viewBox dimensions".into());}
    let extent=vb[2].max(vb[3])*4.;
    let mut count=0;
    for node in root.descendants(){
        if node.is_text(){if !node.text().unwrap_or("").trim().is_empty(){return Err("SVG text unsupported".into());}continue;}
        if !node.is_element(){return Err("unsupported SVG node".into());}
        count+=1;
        let tag=node.tag_name().name();
        if count>64||node.ancestors().count()>10||node.tag_name().namespace()!=ns||!matches!(tag,"svg"|"g"|"path"|"rect"|"circle"|"ellipse"|"line"|"polyline"|"polygon")||(tag=="svg"&&node!=root){return Err("unsupported SVG element or complexity limit".into());}
        for attr in node.attributes(){
            let k=attr.name();let v=attr.value();
            if attr.namespace().is_some()||v.len()>1024{return Err("unsupported SVG attribute".into());}
            let ok=match k{
                "viewBox"=>node==root,
                "width"|"height"|"r"|"rx"|"ry"=>number(v).is_some_and(|x|x>=0.&&x<=extent),
                "x"|"y"|"x1"|"x2"|"y1"|"y2"|"cx"|"cy"=>number(v).is_some_and(|x|x.abs()<=extent),
                "fill"|"stroke"=>color(v),
                "opacity"|"fill-opacity"|"stroke-opacity"=>number(v).is_some_and(|x|(0.0..=1.0).contains(&x)),
                "stroke-width"=>number(v).is_some_and(|x|x>=0.&&x<=vb[2].min(vb[3])*0.10),
                "fill-rule"=>matches!(v,"evenodd"|"nonzero"),
                "stroke-linecap"=>matches!(v,"butt"|"round"|"square"),
                "stroke-linejoin"=>matches!(v,"miter"|"round"|"bevel"),
                "points"=>numbers(v).is_some_and(|a|a.len()>=4&&a.len()%2==0&&a.iter().all(|x|x.abs()<=extent)),
                // Absolute, whitespace/comma separated coordinates only; no relative accumulation or arcs.
                "d"=>v.bytes().all(|c|c.is_ascii_whitespace()||c.is_ascii_digit()||b".,-+MLHVCSQTZ".contains(&c))&&
                    v.starts_with('M')&&v.split(|c:char|"MLHVCSQTZ".contains(c)).all(|p|numbers(p).is_some_and(|a|a.iter().all(|x|x.abs()<=extent))),
                _=>false
            };
            if !ok{return Err(format!("unsupported SVG attribute {k}"));}
        }
    }
    if count<2{return Err("empty SVG layer".into());}
    Ok(())
}
pub fn raster(src:&str,w:u32,h:u32)->R<RgbaImage>{
    if w==0||h==0||w>4096||h>4096||u64::from(w)*u64::from(h)>8_500_000{return Err("SVG raster budget exceeded".into());}
    let doc=clipen_export::import_svg(src).map_err(|e|e.to_string())?;
    if doc.shapes.is_empty(){return Err("empty SVG geometry".into());}
    let im=clipen_render::render_document(&doc,w,h);
    RgbaImage::from_raw(im.width,im.height,im.pixels).ok_or_else(||"invalid Clipen raster".into())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn safe_svg_alpha_and_color(){
        let src=r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="M 20 20 L 80 20 L 80 80 L 20 80 Z" fill="#476c58"/></svg>"##;
        validate(src).unwrap();
        let im=raster(src,200,200).unwrap();
        assert_eq!(im.get_pixel(0,0).0,[0,0,0,0]);
        assert_eq!(im.get_pixel(100,100).0,[71,108,88,255]);
        for v in [r#"<svg viewBox="0 0 100 100"><image href="file:///etc/passwd"/></svg>"#,r#"<svg viewBox="0 0 100 100"><path d="M 1 1 L 9999999 1 Z"/></svg>"#,r#"<svg viewBox="0 0 100 100"><script/></svg>"#]{assert!(validate(v).is_err());}
    }
}
