import {CARD,COLUMN} from './graph.js';
import {DETAIL_Z} from './route-layout.js';
export class Camera {
  constructor(surface,graph,draw) {
    this.surface=surface; this.graph=graph; this.draw=draw;
    this.x=0;this.y=0;this.z=.9;this.frame=0;this.suppressUntil=0;this.fitOnResize=false;
    this.resize=new ResizeObserver(()=>{
      if(this.fitOnResize) this.fit();
      else if(this.z<this.minimum())this.zoom(this.minimum());
      else this.update();
    });
    this.resize.observe(surface);
    surface.addEventListener('pointerdown',e=>{
      if(!e.isPrimary||e.button!==0||e.target.closest('.map-heading,#passages'))return;
      this.drag={id:e.pointerId,x:e.clientX,y:e.clientY,ox:this.x,oy:this.y,moved:false};
    });
    surface.addEventListener('pointermove',e=>{
      const d=this.drag;if(!d||d.id!==e.pointerId)return;
      const dx=e.clientX-d.x,dy=e.clientY-d.y;
      if(!d.moved && Math.hypot(dx,dy)<5)return;
      if(!d.moved){d.moved=true;this.fitOnResize=false;surface.setPointerCapture(e.pointerId);surface.classList.add('dragging');}
      const margin=Math.min(this.w/3,115),half=this.graph.height*this.z/2;
      this.x=Math.max(Math.min(d.ox,margin-this.graph.width*this.z),Math.min(Math.max(d.ox,this.w-margin),d.ox+dx));
      this.y=Math.max(Math.min(d.oy,40-half),Math.min(Math.max(d.oy,this.h-40+half),d.oy+dy));
      this.update();
    });
    const end=e=>{
      if(!this.drag||e.pointerId!==this.drag.id)return;
      if(this.drag.moved)this.suppressUntil=performance.now()+300;
      this.drag=null; surface.classList.remove('dragging');
    };
    window.addEventListener('pointerup',end);window.addEventListener('pointercancel',end);
    window.addEventListener('blur',()=>{this.drag=null;surface.classList.remove('dragging');});
    surface.addEventListener('click',e=>{
      if(e.detail && performance.now()<this.suppressUntil){e.preventDefault();e.stopImmediatePropagation();}
    },true);
  }
  get w(){return this.surface.clientWidth;}
  get h(){return this.surface.clientHeight;}
  minimum(){return Math.max(.00001,Math.min((this.w-35)/this.graph.width,(this.h-30)/this.graph.height,1));}
  update(){
    if(!this.frame)this.frame=requestAnimationFrame(()=>{this.frame=0;this.draw();});
  }
  flush(){
    if(!this.frame)return;
    cancelAnimationFrame(this.frame);this.frame=0;this.draw();
  }
  limit(z){return Math.max(this.minimum(),Math.min(2,z));}
  zoom(z,x=this.w/2,y=this.h/2,node=null){
    this.fitOnResize=false;
    const next=this.limit(z),ratio=next/this.z;
    const oldY=node && this.point(node)[1];
    this.x=x-(x-this.x)*ratio;this.y=y-(y-this.y)*ratio;this.z=next;
    if(node)this.y+=y+(oldY-y)*ratio-this.point(node)[1];
    this.update();
  }
  fit(){this.fitOnResize=true;this.z=this.minimum();this.x=(this.w-(this.graph.width-CARD)*this.z)/2;this.y=this.h/2;this.update();}
  focus(n){
    this.fitOnResize=false;
    this.z=Math.max(.9,this.z);
    let lo=n.y,hi=n.y;
    const nearby=n.options.length?n.outs.map(edge=>edge.b):n.day.nodes;
    for(const v of nearby) if(Math.abs(v.x-n.x)<=COLUMN*3){lo=Math.min(lo,v.y);hi=Math.max(hi,v.y);}
    const pad=Math.min(110,this.h*.33);
    const center=n.route.spine?0:(lo+hi)/2;
    const y=Math.max(pad,Math.min(this.h-pad,this.h*.5+(n.y-center)*this.z));
    this.x=Math.max(110,this.w*.29)-n.x*this.z;this.y=y-n.y*this.z;this.update();
  }
  point(n){return [this.x+n.x*this.z,this.y+(this.z<DETAIL_Z?n.stop.y:n.y)*this.z];}
}
