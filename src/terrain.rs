//! RootCause terrain generator; only the mesh bridge is ours.
use rootcause_terrain::{generate_uplift_ridge,erode_analytical,AnalyticalErosionParams,UpliftParams};
use std::fmt::Write;
const N:usize=33;
pub fn ridge_obj(seed:u32)->Result<String,String>{
    let (mut field,uplift)=generate_uplift_ridge(&UpliftParams{
        width:N,height:N,cell_size_m:8.,peak_height_m:160.,ridge_azimuth_deg:28.,seed:seed as u64
    });
    let params=AnalyticalErosionParams{stages:8,..Default::default()};
    erode_analytical(&mut field,Some(&uplift),&params);
    let stats=field.stats();
    if !stats.relief_m.is_finite() || stats.relief_m<=0.001{return Err("RootCause relief invalid".into());}
    let mut z=vec![0.;N*N];let mut max=0f32;
    // Normalize relief and taper the tile boundary to form an isolated mountain.
    for y in 0..N{for x in 0..N{
        let u=x as f32/(N-1) as f32;let v=y as f32/(N-1) as f32;
        let edge=(u*(1.-u)*v*(1.-v)*16.).max(0.).sqrt();
        let a=((field.get(x,y)-stats.min_z_m)/stats.relief_m).clamp(0.,1.);
        let value=a*edge;
        if !value.is_finite(){return Err("RootCause returned non-finite height".into());}
        z[y*N+x]=value;max=max.max(value);
    }}
    if max<=0.001{return Err("RootCause produced no usable ridge".into());}
    let mut out=String::from("# up: Z\n# RootCause eroded ridge, normalized unit closed mesh\n");
    let idx=|x:usize,y:usize|y*N+x+1;
    for y in 0..N{for x in 0..N{
        writeln!(out,"v {:.8} {:.8} {:.8}",x as f32/(N-1) as f32-0.5,y as f32/(N-1) as f32-0.5,0.015+0.985*z[y*N+x]/max).unwrap();
    }}
    // Counterclockwise top and perimeter; reverse bottom winding.
    for y in 0..N-1{for x in 0..N-1{
        let(a,b,c,d)=(idx(x,y),idx(x+1,y),idx(x+1,y+1),idx(x,y+1));
        writeln!(out,"f {a} {b} {c}\nf {a} {c} {d}").unwrap();
    }}
    let mut ring=Vec::new();
    for x in 0..N-1{ring.push((x,0));}
    for y in 0..N-1{ring.push((N-1,y));}
    for x in (1..N).rev(){ring.push((x,N-1));}
    for y in (1..N).rev(){ring.push((0,y));}
    for &(x,y) in &ring{writeln!(out,"v {:.8} {:.8} 0",x as f32/(N-1) as f32-0.5,y as f32/(N-1) as f32-0.5).unwrap();}
    let center=N*N+ring.len()+1;
    out.push_str("v 0 0 0\n");
    for i in 0..ring.len(){
        let j=(i+1)%ring.len();
        let a=idx(ring[i].0,ring[i].1);let b=idx(ring[j].0,ring[j].1);
        let aa=N*N+i+1;let bb=N*N+j+1;
        writeln!(out,"f {a} {aa} {bb}\nf {a} {bb} {b}\nf {center} {bb} {aa}").unwrap();
    }
    Ok(out)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn deterministic_seed(){let a=ridge_obj(42).unwrap();assert_eq!(a,ridge_obj(42).unwrap());assert_ne!(a,ridge_obj(17).unwrap());assert!(a.lines().filter(|l|l.starts_with("f ")).count()>2000);}
}
