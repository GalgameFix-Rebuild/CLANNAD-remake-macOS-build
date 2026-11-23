//! Text recreation of the original farewell EC title, without bitmap copies.
use super::*;

pub(super) fn draw(frame: &mut Frame, resource: &str, started_ms: u64, clearing_ms: Option<u64>, now: u64) {
    let elapsed=now.saturating_sub(started_ms);
    let intro=resource=="NAGISA_EC_INTRO";
    let clearing=clearing_ms.is_some();
    // GAN0: main title starts after400ms and resolves over50x35ms;
    // its subtitle starts after1400ms and resolves over41x28ms.
    // GAN1: both hold300ms, then fade over33x40ms.
    let fade=if clearing {1.-(elapsed.saturating_sub(300)as f32/1320.).min(1.)}else{1.};
    let reveal=if intro{0.}else if clearing{1.}else{(elapsed.saturating_sub(400)as f32/1750.).min(1.)};
    let subtitle=if intro||clearing{1.}else{(elapsed.saturating_sub(1400)as f32/1148.).min(1.)};
    // Original logo frames slide and sharpen toward the lower right; retain
    // that motion with live glyphs and a restrained fading horizontal trail.
    let left=560.+380.*reveal;let advance=60.-16.*reveal;
    for(index,ch)in "CLANNAD".chars().enumerate(){
        let x=left+index as f32*advance;
        if reveal>0.&&reveal<1. {
            for offset in [-6.,6.] {frame.styled_text(format!("ec.logo.trail.{index}.{offset}"),ch.to_string(),[x+offset*(1.-reveal),605.,60.,58.],44.,[0,0,0,(36.*reveal*(1.-reveal)*fade)as u8],TextStyle{centered:false,..Default::default()});frame.text.last_mut().unwrap().font=FontTarget::Game;}
        }
        frame.styled_text(format!("ec.logo.{index}"),ch.to_string(),[x,605.,60.,58.],44.,[0,0,0,(255.*reveal*fade)as u8],TextStyle{centered:false,..Default::default()});frame.text.last_mut().unwrap().font=FontTarget::Game;
    }
    frame.styled_text("ec.logo.subtitle","- クラナド -",[988.,656.,220.,40.],20.,[0,0,0,(255.*subtitle*fade)as u8],TextStyle{centered:true,..Default::default()});
    frame.text.last_mut().unwrap().font=FontTarget::Japanese;
}
