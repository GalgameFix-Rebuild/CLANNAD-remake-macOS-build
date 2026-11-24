//! seen9999#Z01, in the original 1280×960 coordinate system on a white stage.
use crate::render::Frame;
use clannad_remake::{assets,credits,direction::StageEffects};
fn photograph(f:&mut Frame,resource:&str,alpha:f32) {
 if resource=="SIRO" { f.rect([0.,0.,1280.,720.],[1.,1.,1.,alpha]); }
 else if let Some(i)=credits::photos().iter().position(|p| p.resource==resource) {
  f.image([0.,0.,1280.,720.],credits::texture_start()+i,alpha);
 } else if let Some(a)=assets::art(resource) { f.image([0.,0.,1280.,720.],a.texture,alpha); }
}
pub(super) fn draw(f:&mut Frame,effects:&StageEffects,now:u64) {
 let Some(start)=effects.true_credits else { return; };
 let t=now.saturating_sub(start);
 f.rect([0.,0.,1280.,720.],[1.,1.,1.,(t as f32/25000.).min(1.)]);
 if let Some(i)=credits::CUES.iter().rposition(|(at,_,_)| t>=*at) {
  let(at,resource,fade)=credits::CUES[i];
  if i>0 { photograph(f,credits::CUES[i-1].1,1.); }
  photograph(f,resource,((t-at)as f32/fade as f32).min(1.));
 }
 for (i,at) in [47000,60600,74200,87800,101400].into_iter().enumerate() {
  if t<at || t>=at+13000 { continue; }
  let age=t-at;
  let alpha=if age<5000 {age as f32/5000.}else{1.-age.saturating_sub(8000)as f32/5000.};
  if let Some(a)=assets::art(&format!("SR_ALS_{}",i+1)) { f.image([760.,390.,a.size[0]*0.75,a.size[1]*0.75],a.texture,alpha); }
 }
 if t>=159000 {
  let y=992.-6040.*((t-159000)as f32/86000.).min(1.);
  let fade_start=159000.+(992.+4133.)/6040.*86000.;
  let alpha=1.-((t as f32-fade_start)/2500.).clamp(0.,1.);
  if alpha>0. { for i in 0..3 { if let Some(a)=assets::art(&format!("SR_ALS_NAME_{i}")) {f.image([160.,y*0.75+i as f32*1500.,960.,1500.],a.texture,alpha);} } }
 }
 if let Some((start,duration))=effects.true_credits_skip_fade {f.rect([0.,0.,1280.,720.],[1.,1.,1.,(now.saturating_sub(start)as f32/duration.max(1)as f32).min(1.)]);}
}
