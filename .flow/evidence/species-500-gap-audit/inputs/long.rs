use telperion_core::{mesh,params,Solid};
use telperion_render::*;
use serde_json::Value;
fn main(){
 let gpu=pollster::block_on(Gpu::request(None)).unwrap();
 eprintln!("{}",gpu.adapter.name);
 let mut r=Renderer::new(gpu,STILL_FORMAT);
 r.set_figure(false);
 let cases:Value=serde_json::from_str(&std::fs::read_to_string("cases.json").unwrap()).unwrap();
 for id in std::env::args().skip(1){
 let row=&cases[&id];eprintln!("start {id}");
 let mut v=params::metadata(&params::by_identity(row[0].as_str().unwrap()).unwrap());
 for (k,x) in row[1].as_object().unwrap(){*v.pointer_mut(k).unwrap_or_else(||panic!("{k}"))=x.clone();}
 let f=match params::parse(&v){Ok(t)=>t,Err(e)=>{eprintln!("{id} {e}");continue}};
 std::fs::write(format!("{id}.json"),v.to_string()).unwrap();
 let result=if id.starts_with("20p"){
 let mut s=mesh::GrowthSession::begin(f.clone()).unwrap();
 for yr in (8..=73).step_by(5){let a=yr as f64;s.grow_to(a).unwrap();eprintln!("{:?}",s.cut(&Solid::from_world([0.;3],0.,&[([0.,2.4,0.],[0.,-1.,0.])])).unwrap());}
 s.grow_to(f.age).unwrap();s.drawn(f.age)
 }else{mesh::drawn(&f)};
 let m=match result{Ok(t)=>t,Err(e)=>{eprintln!("{id} {e}");continue}};
 let c=&m.curve;
 let b=m.bounds;let h=b.max.y-b.min.y;let w=(b.max.x-b.min.x).max(b.max.z-b.min.z);
 let roots=c.runs.iter().filter(|a|a.root).count();
 let d=c.runs.iter().filter(|a|!a.root).map(|a|a.largest_radius*2.).fold(0.,f64::max);
 let o=m.organ.as_ref().map_or(0,|a|a.instances.len());
 println!("{id} {h:.2} {w:.2} {d:.3} {} {roots} {} {o} {} {}",c.runs.len(),m.foliage_instances(),c.sites.len(),c.fillets.len());
 let inst=&m.foliage.instances;
 let mut xx=0.; let mut zz=0.;let mut xz=0.;
 for i in 0..inst.len(){let a=inst.matrix(i); let (x,z)=(a[4] as f64,a[6] as f64);xx+=x*x;zz+=z*z;xz+=x*z;}
 let ang=(2.*xz).atan2(xx-zz)/2.;
 let span=((xx+zz-((xx-zz).powi(2)+4.*xz*xz).sqrt()).max(0.)/(xx+zz)).sqrt();
 let peak=c.points.iter().map(|p|p.centre.y).fold(0.,f64::max);
 let dirs=[0.12,0.32,0.5].map(|y|c.points.iter().filter(|p|(p.centre.y-y*peak).abs()<peak*0.04).map(|p|p.radius*2.).fold(0.,f64::max));
 eprintln!("orientation {id} {span:.5} {:.1} peak {peak:.2} {dirs:.3?}",ang.to_degrees());
 r.submit(&m).unwrap(); r.set_family(&f);
 for (i,view) in row[2].as_array().unwrap().iter().enumerate(){
 r.set_view(if view[0]=="bare"{View::Bare}else{View::Whole});
 let bounds=r.bounds().unwrap();
 let cam=shot_pose(bounds,1.,GROUND_REACH,&Shot{fill:view[1].as_f64().unwrap_or(0.78),target_height:view[2].as_f64().unwrap_or(0.5),distance:view[3].as_f64().unwrap_or(0.),azimuth:view[4].as_f64().unwrap_or(115.),elevation:view[5].as_f64().unwrap_or(8.),..Shot::default()});
 let still=render(&mut r,&cam,672,672).unwrap();
 write_png(std::path::Path::new(&format!("{id}-{i}.png")),&still).unwrap();
 }
 }
}
