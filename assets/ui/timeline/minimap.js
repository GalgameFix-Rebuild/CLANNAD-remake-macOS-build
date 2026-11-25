import {CARD} from './graph.js';
import {ATLAS_Z} from './viewport.js';
import {DETAIL_Z} from './route-layout.js';

const clamp=(n,min,max)=>Math.max(min,Math.min(max,n));

export function createMinimap(panel,cam,atlas,slots,onNavigate){
  const graph=cam.graph, plot=panel.querySelector('.mini-plot');
  const canvas=plot.querySelector('canvas'), frame=plot.querySelector('.mini-frame');
  const toX=x=>cam.axis.project(x,0)/graph.width;
  const fromX=f=>cam.axis.unproject(f*graph.width,0);
  const rowByRoute=new Map();
  slots.forEach((routes,row)=>routes.forEach(route=>rowByRoute.set(route,row)));
  const compactHeight=graph.overview.stops.reduce((max,s)=>Math.max(max,Math.abs(s.y)),0)+100;
  panel.style.setProperty('--book-seam',clamp(toX(graph.bookBoundary),0,1)*100+'%');

  let mode='',heightScale=1,paintKey='',drag=null,pendingRow=null;
  // Spread the crowded central lanes while keeping the outermost branches reachable.
  const toY=y=>.5+.5*Math.asinh(y/450)/heightScale;
  const fromY=f=>450*Math.sinh((2*f-1)*heightScale);

  function paint(){
    const w=plot.clientWidth,h=plot.clientHeight,dpr=Math.min(devicePixelRatio||1,2);
    const key=[mode,w,h,dpr].join('/');
    if(key===paintKey || !w || !h)return;
    paintKey=key;
    canvas.width=Math.round(w*dpr);canvas.height=Math.round(h*dpr);
    const pen=canvas.getContext('2d');pen.scale(dpr,dpr);
    function mark(route,left,right,y){
      const x=toX(left)*w,end=toX(right)*w;
      pen.fillStyle=route.color;
      pen.fillRect(x,y*h-0.7,Math.max(1,end-x),route.spine?1.8:1.35);
    }
    if(mode==='atlas'){
      for(const r of graph.routes){
        const y=(rowByRoute.get(r)+.5)/slots.length;
        for(const s of r.spans)mark(r,s.first.x,s.last.x+CARD/2,y);
      }
    }else{
      const compact=mode==='compact';
      heightScale=Math.asinh((compact?compactHeight:graph.height/2)/450);
      for(const n of compact?graph.overview.stops:graph.nodes){
        mark(n.route,n.x-CARD/2,n.x+CARD/2,toY(n.y));
      }
    }
  }

  function atlasWindow(){
    const row=atlas.querySelector('.atlas-row:not([hidden])');
    const pitch=row?.offsetHeight||31;
    const body=atlas.querySelector('.atlas-tracks'),axis=atlas.querySelector('.atlas-axis');
    const height=Math.min(body.offsetHeight,Math.max(1,atlas.clientHeight-axis.offsetHeight));
    return {pitch,height,top:atlas.scrollTop};
  }
  function interval(start,end,size,minSize){
    const lo=clamp(start,0,1)*size,hi=clamp(end,0,1)*size;
    const length=Math.min(size,Math.max(minSize,hi-lo));
    return [clamp((lo+hi-length)/2,0,size-length),length];
  }
  function updateFrame(){
    if(panel.hidden)return;
    const w=plot.clientWidth,h=plot.clientHeight;
    const [x,width]=interval(toX(cam.worldAt(0)),toX(cam.worldAt(cam.w)),w,7);
    let top,bottom;
    if(mode==='atlas'){
      const v=atlasWindow(),full=v.pitch*slots.length;
      top=v.top/full;bottom=(v.top+v.height)/full;
    }else{
      top=toY(-cam.y/cam.z);bottom=toY((cam.h-cam.y)/cam.z);
    }
    const [y,height]=interval(top,bottom,h,6);
    Object.assign(frame.style,{left:x+'px',top:y+'px',width:width+'px',height:height+'px'});
  }
  function render(show){
    panel.hidden=!show;
    if(!show){drag=null;pendingRow=null;return;}
    mode=cam.z<ATLAS_Z?'atlas':cam.z<DETAIL_Z?'compact':'detail';
    paint();
    if(pendingRow!==null && mode==='atlas'){
      const v=atlasWindow();
      atlas.scrollTop=pendingRow*slots.length*v.pitch-v.height/2;
    }
    pendingRow=null;updateFrame();
  }
  function center(){
    const x=toX(cam.worldAt(cam.w/2));
    if(mode!=='atlas')return {x,y:toY((cam.h/2-cam.y)/cam.z)};
    const v=atlasWindow();
    return {x,y:(v.top+v.height/2)/(v.pitch*slots.length)};
  }
  function move(x,y){
    const worldX=fromX(clamp(x,0,1));
    cam.fitOnResize=false;
    cam.x=cam.w/2-cam.axis.project(worldX,cam.z)*cam.z;
    if(mode==='atlas')pendingRow=clamp(y,0,1);
    else cam.y=cam.h/2-fromY(clamp(y,0,1))*cam.z;
    onNavigate(worldX);cam.update();
  }
  function point(e){
    const r=plot.getBoundingClientRect();
    return {x:(e.clientX-r.left)/r.width,y:(e.clientY-r.top)/r.height};
  }
  plot.addEventListener('pointerdown',e=>{
    if(!e.isPrimary || e.button!==0)return;
    e.preventDefault();plot.focus({preventScroll:true});
    const p=point(e),c=center(),r=frame.getBoundingClientRect();
    const inside=e.clientX>=r.left && e.clientX<=r.right && e.clientY>=r.top && e.clientY<=r.bottom;
    drag={id:e.pointerId,dx:inside?c.x-p.x:0,dy:inside?c.y-p.y:0};
    plot.setPointerCapture(e.pointerId);
    if(!inside)move(p.x,p.y);
  });
  plot.addEventListener('pointermove',e=>{
    if(drag?.id!==e.pointerId)return;
    const p=point(e);move(p.x+drag.dx,p.y+drag.dy);
  });
  plot.addEventListener('lostpointercapture',()=>{drag=null;});
  plot.addEventListener('keydown',e=>{
    const step={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];
    if(!step)return;
    e.preventDefault();e.stopPropagation();
    const c=center();
    move(c.x+step[0]*frame.offsetWidth/plot.clientWidth/2,
         c.y+step[1]*frame.offsetHeight/plot.clientHeight/2);
  });
  atlas.addEventListener('scroll',()=>{if(mode==='atlas')updateFrame();},{passive:true});
  return render;
}
