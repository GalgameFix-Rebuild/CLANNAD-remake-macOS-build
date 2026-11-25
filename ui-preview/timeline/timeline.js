import {buildGraph,caption,CARD,COLUMN} from './graph.js';
import {cardHeight, CHOICE_HEADER, traceNode, traceOption} from './branches.js';
import {Camera,ATLAS_Z} from './viewport.js';
import {DETAIL_Z} from './route-layout.js';
import {createMinimap} from './minimap.js';

const $=s=>document.querySelector(s);
function el(tag,cls,text){
  const e=document.createElement(tag);if(cls)e.className=cls;if(text!=null)e.textContent=text;return e;
}
function button(cls,text,action){const e=el('button',cls,text);e.type='button';e.onclick=action;return e;}
const api=new URL('./api/',import.meta.url);
const picture=(n,large=false)=>new URL('image?id='+encodeURIComponent(n.id)+(large?'&large=1':''),api).href;
let map,cam,current,chosen,filter=null,visible=null,bookmark,dirs,atlasDay='',viewMode='',rendered=new Map(),folded=new Set(),seen=new Set(),active=new Set();
const stage=$('#stage'), nodesLayer=$('#nodes'), tracks=$('#tracks'), atlas=$('#atlas');
const routeList=$('#route-list');
const mountAtlasHover=atlasHover(atlas);
const ctx=tracks.getContext('2d');
const isSmall=()=>matchMedia('(max-width:650px)').matches;
let dirOpen=!isSmall();
let noticeTimer, hovered=null, pinned=null, hoverNode=null, library=false, libraryKey=null;
let focusedOption=null, nodeTrail=null;
const theme=getComputedStyle(document.documentElement);
const upstreamColor=theme.getPropertyValue('--upstream').trim(),downstreamColor=theme.getPropertyValue('--downstream').trim();
const spineBand=theme.getPropertyValue('--spine-band').trim(),savedPath=theme.getPropertyValue('--leaf').trim(),paper=theme.getPropertyValue('--canvas').trim();
let wheelAnchor=null;
let legendBook=null;
let routeSlots,renderMinimap;
const bookKey=after=>after?'after':'school';
const bookTitle=after=>after?'After Story':'学园篇';
function setLegend(after){
  const key=bookKey(after);
  if(legendBook===key)return;
  legendBook=key;document.body.dataset.legend=key;
  $('#legend-title').textContent=bookTitle(after);
  for(const row of atlas.querySelectorAll('.atlas-row'))row.dataset.route=row.dataset[key]||'';
  routeList.scrollTop=0;
  if(dirOpen && !atlas.hidden)atlas.scrollTop=0;
}
function legendAt(e){
  const target=e.target;
  if(target.closest('#navigator'))return;
  const item=target.closest('[data-book]');
  if(item){setLegend(item.dataset.book==='after');return;}
  if(e.type==='focusin' || library || target.closest('.map-heading'))return;
  let x;
  if(cam.z<ATLAS_Z){
    const plot=atlas.querySelector('.axis-plot')?.getBoundingClientRect();
    if(!plot || e.clientX<plot.left || e.clientX>plot.right)return;
    x=(e.clientX-plot.left)/plot.width*cam.w;
  }else{
    x=e.clientX-stage.getBoundingClientRect().left;
    if(x<0||x>cam.w)return;
  }
  setLegend(cam.worldAt(x)>=map.bookBoundary);
}
function currentTrace(){
  const row=hovered || (!hoverNode && (focusedOption || pinned));
  if(row)return traceOption(row);
  if(!hoverNode)return null;
  if(nodeTrail?.source!==hoverNode)nodeTrail=traceNode(hoverNode);
  return nodeTrail;
}
function edgeColor(trail,edge){
  return trail.color || (trail.forwardEdges.has(edge)?downstreamColor:upstreamColor);
}
const onRoute=(n,r)=>!r || n.route===r || ((n.route.spine||n.passage?.shared) && n.passage.routes.has(r));
const spineName=n=>n.route.after?'主线':'共通线';
function resetTrace(){hovered=null;pinned=null;hoverNode=null;focusedOption=null;}
function setLibrary(value){
  library=value;libraryKey=null;hideDetails();resetTrace();cam.update();
}

function notify(text){
  const e=$('#feedback');e.textContent=text;e.hidden=false;clearTimeout(noticeTimer);noticeTimer=setTimeout(()=>e.hidden=true,1400);
}
const visibleNode=n=>!visible||visible.has(n);
function clearFolds(){folded.clear();visible=null;}
function setDir(open){
  dirOpen=open;$('#directory').hidden=!open;$('#expand').hidden=open;
  if(open && !atlas.hidden)atlas.scrollTop=routeList.scrollTop;
  cam?.update();
}
function toolbar(){
  $('#out').onclick=()=>zoomAtCenter(cam.z/1.22);$('#in').onclick=()=>zoomAtCenter(cam.z*1.22);
  $('#scale').onclick=()=>zoomAtCenter(1);$('#fit').onclick=()=>{library=false;filter=null;hideDetails();clearFolds();cam.fit();};
  $('#locate').onclick=()=>{library=false;filter=null;clearFolds();hideDetails();setLegend(current.route.after);chosen=current;cam.focus(current);stage.focus();};
  $('#all').onclick=()=>{filter=null;hideDetails();cam.update();if(isSmall())setDir(false);};
  $('#collapse').onclick=()=>setDir(false);$('#expand').onclick=()=>setDir(true);
  $('#shared-view').onclick=()=>setLibrary(!library);
  setDir(dirOpen);
}
function chooseRoute(route, target){
  setLegend(route.after);
  if(library && !target){filter=route;libraryKey=null;if(isSmall())setDir(false);cam.update();return;}
  library=false;
  const anchor=cam.z<ATLAS_Z?-Infinity:(cam.w*.5-cam.x)/cam.z;
  const node=target || (anchor===-Infinity?route.nodes[0]:route.nodes.reduce((a,b)=>Math.abs(b.x-anchor)<Math.abs(a.x-anchor)?b:a));
  if(!visibleNode(node))clearFolds();
  filter=route;chosen=node;hideDetails();if(isSmall())setDir(false);cam.focus(node);stage.focus();
}
function directory(){
  dirs=new Map();
  const school=map.spatialRoutes.filter(r=>!r.after), after=map.spatialRoutes.filter(r=>r.after);
  routeSlots=Array.from({length:Math.max(school.length,after.length)},(_,i)=>[school[i],after[i]].filter(Boolean));
  const fragment=document.createDocumentFragment();
  for(const routes of routeSlots){
    const slot=el('div','route-slot');
    for(const route of routes){
      const b=button(route.spine?'spine-route':'',null,()=>chooseRoute(route));
      b.dataset.legendBook=bookKey(route.after);b.dataset.route=route.id;b.style.setProperty('--route',route.color);
      b.append(el('i','swatch'),el('span','',route.name));
      if(route===current.route)b.append(el('span','saved-mark','当前'));
      slot.append(b);dirs.set(route,b);
    }
    fragment.append(slot);
  }
  routeList.replaceChildren(fragment);
  routeList.addEventListener('scroll',()=>{if(!atlas.hidden && dirOpen)atlas.scrollTop=routeList.scrollTop;});
  atlas.addEventListener('scroll',()=>{if(!atlas.hidden && dirOpen)routeList.scrollTop=atlas.scrollTop;});
}
function targetLink(n, text=n.title) {
  const b=button('detail-link',text,()=>{endpoint(n);showDetails(n);});
  b.style.setProperty('--route',n.route.color);
  b.title=n.title;
  return b;
}
function relation(label, pairs){
  const row=el('div','relation');row.append(el('small','',label));
  for(const [route,n] of pairs) row.append(targetLink(n,route.name));
  return row;
}
function showDetails(n, row=null){
  setLegend(n.route.after);
  chosen=n;pinned=row;const d=$('#details');d.hidden=false;$('#detail-image').src=picture(n,true);
  $('#detail-title').textContent=n.title;
  $('#detail-meta').textContent=[n.route.after?'After Story':'学园篇',n.day.name,n.route.name, n===current?'当前位置':seen.has(n.id)?'已走过':'未走过'].join('　·　');
  const info=$('#detail-text');info.replaceChildren();
  if(!row && n.returns.length){
    info.append(relation('汇回'+spineName(n),new Map(n.returns.map(e=>[e.a.route,e.a]))));
  }else if(!row && n.enters.length){
    const routes=el('div','relation');routes.append(el('small','','从'+spineName(n)+'分出'));
    for(const source of new Set(n.enters.map(e=>e.a)))routes.append(targetLink(source,caption(source.title)));
    info.append(routes);
  }
  if(row){
    const links=el('div','relation');links.append(el('small','',row.option.text+' 的去向'));
    for(const t of row.targets) links.append(targetLink(t));
    if(!row.targets.length) links.append(el('span','','无后续场景'));
    info.append(links);
    const returns=traceOption(row).returns;
    if(returns.size){
      const joins=el('div','relation');joins.append(el('small','','汇回'+spineName(n)));
      for(const dest of returns)joins.append(targetLink(dest,caption(dest.title)));
      info.append(joins);
    }
  } else if(n.passage?.shared) {
    const p=n.passage;
    if(p.together.length){
      const row=el('div','relation');row.append(el('small','','共有这段剧情'));
      for(const r of p.together) row.append(el('span','',r.name));
      info.append(row);
    }
    const incoming=[...p.incoming].filter(([r])=>!n.returns.some(e=>e.a.route===r));
    if(incoming.length) info.append(relation('从这些路线汇入',incoming));
    if(p.outgoing.size) info.append(relation('随后可通往',p.outgoing));
    if(p.nodes.length>1){
      const group=el('details','passage-scenes'), summary=el('summary','',p.nodes.length+' 个连续节点');
      group.append(summary,...p.nodes.map(t=>targetLink(t,caption(t.title))));info.append(group);
    }
    if(p.section.parts.length>1){
      const entries=el('details','passage-scenes');
      entries.append(el('summary','',p.section.parts.length+' 个共通入口'),
        ...p.section.parts.map(part=>targetLink(part.first,caption(part.first.title))));
      info.append(entries);
    }
  } else if(n.options.length){
    const links=el('div','relation');links.append(el('small','','选择'));
    for(const r of n.rows)links.append(button('detail-link',r.option.text,()=>showDetails(n,r)));
    info.append(links);
  }
  cam.update();
}
function hideDetails(){$('#details').hidden=true;resetTrace();}
function entry(n){showDetails(n);notify('剧情入口 · '+caption(n.title));}
function fold(n){
  if(folded.has(n))folded.delete(n);else folded.add(n);
  visible=map.visible(folded);hideDetails();cam.update();
}
function nodeView(n,mode){
  const dot=mode==='dot',choice=mode==='card'&&n.options.length>0,shared=n.passage?.shared;
  const group=el('div','node');
  const b=el('button','entry');b.type='button';b.setAttribute('aria-label',n.route.name+' · '+n.title);b.title=n.title;
  group.dataset.id=n.id;group.dataset.mode=mode;group.dataset.route=n.route.id;group.dataset.book=bookKey(n.route.after);group.style.setProperty('--route',n.route.color);
  if(!dot){
    const img=el('img','still');img.alt='';img.draggable=false;img.src=picture(n);b.append(img);
    let label=n.route.name;
    if(n.returns.length)label='汇回'+spineName(n);
    else if(n.enters.length)label='分入'+n.route.name;
    else if(shared)label=n.route.spine?'多线共通':n.route.name;
    if(n.options.length)label+=' · 选择';
    b.append(el('span','route-chip',label));
    if(choice) b.append(el('span','question ellipsis',caption(n.title)));
    else {
      const cap=el('span','caption');
      const text=mode==='sample'&&n.options.length?n.rows.map(r=>r.option.text).join(' / '):caption(n.title);
      cap.append(el('span','ellipsis',text));b.append(cap);
      if(shared && mode==='card'){
        const p=n.passage, joins=p.incoming.size>1;
        const together=p.together.length>1;
        const routes=together?p.together:(joins?[...p.incoming.keys()]:[...p.outgoing.keys()]);
        const label=el('span','shared-ribbon');
        for(const r of routes){
          const stroke=el('i');stroke.style.background=r.color;label.append(stroke);
        }
        label.append(el('span','',routes.length+' 条路线'+(together?'共用':joins?'汇入':'分出')));b.append(label);
      }
    }
  }
  group.append(b);
  if(choice){
    const answers=el('div','answers');
    for(const row of n.rows){
      const names=[...new Set(row.targets.map(t=>t.route.name))];
      const dest=row.targets.length===1?caption(row.targets[0].title):row.targets.length?names.join(' / ')+' · '+row.targets.length+' 个剧情入口':'无后续场景';
      const opt=button('answer',null,ev=>{ev.stopPropagation();showDetails(n,pinned===row?null:row);});
      opt.dataset.option=row.index;opt.style.setProperty('--branch',row.color);
      opt.setAttribute('aria-label',row.option.text+'，'+dest);opt.title=row.option.text+' → '+row.targets.map(t=>t.title).join(' / ');
      opt.append(el('strong','ellipsis',row.option.text),el('small','ellipsis',dest),el('i','socket'));
      const enter=()=>{hovered=row;cam.update();}, leave=()=>{if(hovered===row)hovered=null;cam.update();};
      opt.onpointerenter=enter;opt.onpointerleave=leave;
      opt.onfocus=()=>{if(opt.matches(':focus-visible'))focusedOption=row;cam.update();};
      opt.onblur=()=>{if(focusedOption===row)focusedOption=null;cam.update();};
      opt.ondblclick=ev=>ev.stopPropagation();answers.append(opt);
    }
    group.append(answers);
    const f=button('fold','−',e=>{e.stopPropagation();fold(n);});group.append(f);
  }
  if(n===current)group.append(el('span','here',bookmark.path?.length?'当前位置':'故事起点'));
  group.onpointerenter=()=>{hoverNode=n;cam.update();};
  group.onpointerleave=()=>{if(hoverNode===n)hoverNode=null;cam.update();};
  b.onclick=e=>{
    e.stopPropagation();
    if(mode!=='card')cam.focus(n);
    showDetails(n);
    if(mode!=='card' && n.stop.nodes.length>1){
      const versions=el('div','relation');versions.append(el('small','','同处的剧情入口'));
      for(const v of n.stop.nodes.filter(visibleNode))versions.append(targetLink(v,caption(v.title)));
      $('#detail-text').append(versions);
    }
    stage.focus({preventScroll:true});
  };
  b.ondblclick=e=>{e.stopPropagation();entry(n);};
  return group;
}
function dims(n,z){return [CARD*z,cardHeight(n)*z];}
function roundedPath(path,points,radius){
  path.moveTo(...points[0]);
  for(let i=1;i<points.length-1;i++){
    const a=points[i-1],b=points[i],c=points[i+1];
    const r=Math.min(radius,Math.hypot(a[0]-b[0],a[1]-b[1])/2,Math.hypot(c[0]-b[0],c[1]-b[1])/2);
    path.arcTo(...b,...c,r);
  }
  path.lineTo(...points.at(-1));
}
function drawSpine(z,w,h){
  const label=$('#spine-label'),y=cam.y,half=Math.max(14,70*z);
  label.hidden=true;
  if(y+half<0 || y-half>h)return;
  for(const run of map.spineRuns){
    const left=Math.max(0,cam.x+(run.first-CARD/2)*z),right=Math.min(w,cam.x+(run.last+CARD/2)*z);
    if(right<=left)continue;
    ctx.fillStyle=spineBand;ctx.fillRect(left,y-half,right-left,2*half);
    if(label.hidden && right-left>60 && y-half>23 && y-half<h){
      label.textContent=run.route.name;
      label.style.left=(left+6)+'px';label.style.top=(y-half-20)+'px';label.hidden=false;
    }
  }
}
function drawOverviewLines(z,w,h,trail){
  const paths=new Map(), hoveredEntry=hoverNode||chosen;
  const inFrame=(x,y)=>x>=0 && x<=w && y>=0 && y<=h;
  for(const {a,b,edges} of map.overview.connections){
    const x0=cam.x+a.x*z,x1=cam.x+b.x*z,y0=cam.y+a.y*z,y1=cam.y+b.y*z;
    if(Math.max(x0,x1)<0 || Math.min(x0,x1)>w || Math.max(y0,y1)<0 || Math.min(y0,y1)>h)continue;
    if(visible && !edges.some(e=>visibleNode(e.a)&&visibleNode(e.b)&&!folded.has(e.a)))continue;
    const cross=a.route!==b.route,spine=a.route.spine&&b.route.spine;
    const traced=trail && edges.find(e=>trail.edges.has(e) && !folded.has(e.a) && visibleNode(e.a) && visibleNode(e.b));
    const inspected=hoveredEntry?.stop===a||hoveredEntry?.stop===b;
    const route=b.route.spine?a.route:b.route;
    const selected=filter && (a.route===filter || b.route===filter);
    const long=Math.abs(x1-x0)>COLUMN*4*z || x1<=x0;
    if(long && !traced && !inspected && !selected && !(cross && inFrame(x0,y0)&&inFrame(x1,y1)))continue;
    const alpha=traced ? 1 : (trail || (filter&&!selected)) ? .15 : inspected||selected ? .98 : cross ? .84 : spine ? .86 : .67;
    const width=traced||inspected||selected?3.6:spine?3.2:cross?2.7:2.2;
    const color=traced?edgeColor(trail,traced):route.color, key=[color,alpha,width].join('/');
    if(!paths.has(key))paths.set(key,{path:new Path2D(),color,alpha,width});
    const path=paths.get(key).path;
    path.moveTo(x0,y0);
    if(long && a.y===b.y){
      const offset=(a.route.rank<0?-1:1)*Math.max(9,Math.min(26,50*z));
      path.bezierCurveTo(x0+(x1-x0)*.22,y0+offset,x1-(x1-x0)*.22,y1+offset,x1,y1);
    }else{
      const mid=(x0+x1)*.5;
      path.bezierCurveTo(mid,y0,mid,y1,x1,y1);
    }
  }
  for(const {path,color,alpha,width} of [...paths.values()].sort((a,b)=>a.alpha-b.alpha)){
    ctx.strokeStyle=color;ctx.globalAlpha=alpha;ctx.lineWidth=width;ctx.lineCap='round';ctx.stroke(path);
  }
  ctx.globalAlpha=1;
}
function sampleSize(z){return [Math.min(142,Math.max(98,COLUMN*z-18)),Math.min(76,Math.max(52,132*z))];}
function overviewNodes(w,h,z,trail){
  const candidates=[];
  for(const stop of map.overview.stops){
    const x=cam.x+stop.x*z,y=cam.y+stop.y*z;
    if(x<-72||x>w+72||y<-40||y>h+40)continue;
    const held=wheelAnchor?.node.stop===stop && visibleNode(wheelAnchor.node);
    const base=held?wheelAnchor.node:chosen.stop===stop&&visibleNode(chosen)?chosen:current.stop===stop&&visibleNode(current)?current:stop.nodes.find(visibleNode);
    if(!base)continue;
    // Keep the same sample and dot positions when a grouped stop changes its highlighted member.
    const weight=held?14:base===chosen?12:base===current?10:base.returns.length?8:base.enters.length?7:base.options.length?5:1;
    const member=trail && (trail.source.stop===stop?trail.source:stop.nodes.find(n=>visibleNode(n) && trail.nodes.has(n)));
    const n=member||base;
    candidates.push({n,x,y,weight,held});
  }
  candidates.sort((a,b)=>b.weight-a.weight || a.x-b.x);
  const samples=[],[cardWidth,cardHeight]=sampleSize(z);
  return candidates.map(({n,x,y,weight,held})=>{
    const free=x>=cardWidth/2&&x<=w-cardWidth/2&&y>=cardHeight/2&&y<h-cardHeight/2 &&
      samples.every(s=>Math.abs(s.y-y)>cardHeight+8 || Math.abs(s.x-x)>cardWidth*(s.route===n.route && weight<=5?1.9:1)+8);
    if(held?wheelAnchor.mode==='sample':free){samples.push({x,y,route:n.route});return {n,x,y,mode:'sample',nw:cardWidth,nh:cardHeight};}
    return {n,x,y,mode:'dot',nw:14,nh:14};
  });
}
function drawLines(tracing){
  const z=cam.z,w=cam.w,h=cam.h;
  const dpr=Math.min(2,window.devicePixelRatio||1);
  const rw=Math.round(w*dpr),rh=Math.round(h*dpr);
  if(tracks.width!==rw||tracks.height!==rh){tracks.width=rw;tracks.height=rh;}
  ctx.setTransform(dpr,0,0,dpr,0,0);ctx.clearRect(0,0,w,h);
  drawSpine(z,w,h);
  if(z<DETAIL_Z){drawOverviewLines(z,w,h,tracing);return;}
  const paths=new Map(), ports=[];
  const inspected=hoverNode||chosen;
  for(const e of map.edges){
    const {a,b,branch}=e;
    if(!visibleNode(a)||!visibleNode(b)||folded.has(a))continue;
    const [sx,sy]=cam.point(a),[tx,ty]=cam.point(b);
    if(Math.max(sx,tx)<-CARD*z||Math.min(sx,tx)>w+CARD*z||
       Math.min(sy,ty,cam.y+e.top*z)>h+150 || Math.max(sy,ty,cam.y+e.bottom*z)<-150)continue;
    const traced=tracing && tracing.edges.has(e), touches=inspected===a||inspected===b;
    const saved=active.has(a.id+'|'+b.id), relevant=onRoute(a,filter)&&onRoute(b,filter);
    const cross=a.route!==b.route && a.route.after===b.route.after;
    const rail=b.route.spine && cross?a.route:b.route;
    const color=traced?edgeColor(tracing,e):(branch?.color || (saved?savedPath:rail.color));
    const alpha=traced ? 1 : tracing ? .15 : !relevant ? .16 : saved||touches ? .96 : branch||cross ? .85 : .65;
    const lw=traced?4.5:saved||cross?3.6:branch||a.route.spine&&b.route.spine?2.8:2.2;
    const layer=traced?3:saved||touches?2:branch?1:0;
    const key=[color,alpha,lw,layer].join('/');
    if(!paths.has(key))paths.set(key,{path:new Path2D(),color,alpha,lw,layer});
    const path=paths.get(key).path;
    const points=e.points.map(([x,y])=>[cam.x+x*z,cam.y+y*z]);
    const [x0,y0]=points[0],[x1,y1]=points.at(-1);
    const distant=Math.abs(a.x-b.x)>COLUMN*4 || Math.abs(a.y-b.y)>800 || b.x<=a.x;
    const endsInFrame=x0>=0 && x0<=w && y0>=0 && y0<=h && x1>=0 && x1<=w && y1>=0 && y1<=h;
    if(distant && !traced && !touches && !saved && !(cross && (endsInFrame || filter===rail))){
      // Off-screen connections get short tails; inspecting either end unfolds the whole path.
      for(const [x,y,dir] of [[x0,y0,1],[x1,y1,-1]]){
        path.moveTo(x,y);path.lineTo(x+dir*11,y);
        for(const k of [15,20]) {path.moveTo(x+dir*k,y);path.lineTo(x+dir*(k+1),y);}
      }
    }else if(b.gridCol===a.gridCol+1 && x1>x0){
      const m=(x0+x1)*.5;
      path.moveTo(x0,y0);path.bezierCurveTo(m,y0,m,y1,x1,y1);
    }else{
      roundedPath(path,points,Math.min(24*z,24));
    }
    if((branch || cross) && x1>=0 && x1<w && y1>=0 && y1<h) ports.push({x:x1-3,y:y1,color,alpha,traced});
  }
  for(const {path,color,alpha,lw,layer} of [...paths.values()].sort((a,b)=>a.layer-b.layer)){
    if(layer===3){
      ctx.lineWidth=lw+4;ctx.strokeStyle=paper;ctx.globalAlpha=1;ctx.stroke(path);
    }
    ctx.globalAlpha=alpha;ctx.strokeStyle=color;ctx.lineWidth=lw;ctx.lineJoin='round';ctx.lineCap='round';ctx.stroke(path);
  }
  for(const p of ports){
    ctx.globalAlpha=p.alpha;ctx.fillStyle=p.color;ctx.beginPath();ctx.arc(p.x,p.y,p.traced?4:2.8,0,Math.PI*2);ctx.fill();
  }
  ctx.globalAlpha=1;
}
function endpoint(n){
  setLegend(n.route.after);
  if(!visibleNode(n))clearFolds();
  chosen=n;hideDetails();cam.focus(n);
}
function atlasTransfers(canvas,rows,x0,x1,focus){
  const body=canvas.parentElement,w=body.clientWidth,h=body.clientHeight;
  if(!w||!h)return;
  const dpr=Math.min(2,window.devicePixelRatio||1);
  canvas.width=Math.round(w*dpr);canvas.height=Math.round(h*dpr);
  const pen=canvas.getContext('2d');pen.scale(dpr,dpr);
  const plot=body.querySelector('.span-plot');
  const left=plot.getBoundingClientRect().left-body.getBoundingClientRect().left, width=plot.clientWidth;
  if(width<=0)return;
  const rowY=new Map([...rows].map(([r,row])=>[r,row.offsetTop+row.offsetHeight*.66]));
  const x=value=>left+Math.max(0,Math.min(1,cam.screenX(value)/cam.w))*width;
  const junctions=new Map();
  for(const {a,b} of map.edges){
    if(a.route.after!==b.route.after || a.route.spine===b.route.spine)continue;
    const route=a.route.spine?b.route:a.route;
    if(focus!==a.route && focus!==b.route)continue;
    if(Math.max(a.x,b.x)<x0 || Math.min(a.x,b.x)>x1)continue;
    const fromCentre=a.route.spine;
    // Keep one departure or return per route and date pair.
    const key=[route.id,fromCentre,a.day.key,b.day.key].join('/');
    const old=junctions.get(key);
    if(!old || (fromCentre?a.x<old.a.x:b.x>old.b.x))junctions.set(key,{a,b,route});
  }
  for(const {a,b,route} of junctions.values()){
    const ax=x(a.x),bx=x(b.x),ay=rowY.get(a.route),by=rowY.get(b.route);
    const bend=Math.abs(bx-ax)<9?8:0;
    pen.beginPath();pen.moveTo(ax,ay);
    pen.bezierCurveTo((ax+bx)/2+bend,ay,(ax+bx)/2+bend,by,bx,by);
    pen.strokeStyle=route.color;pen.lineWidth=2.5;pen.globalAlpha=.98;pen.stroke();
    pen.beginPath();pen.arc(bx,by,2.3,0,2*Math.PI);pen.fillStyle=route.color;pen.fill();
  }
}
function atlasHover(host){
  const marker=el('div','atlas-date-marker'),label=el('b');
  marker.setAttribute('aria-hidden','true');marker.append(label);marker.hidden=true;
  let plot,highlight,ticks=[],pointer=null;

  function show(target,clientX){
    const item=target?.closest('.atlas-route, #route-list button[data-route]');
    if(!host.hidden)highlight?.(item?.dataset.route);
    const span=target?.closest('.atlas-span');
    if(!plot || !span || !host.contains(span) || host.hidden){
      if(!marker.hidden){
        marker.hidden=true;
        for(const {tick} of ticks)tick.classList.remove('beneath-date');
      }
      return;
    }
    const bounds=plot.getBoundingClientRect();
    if(clientX==null){
      const rect=span.getBoundingClientRect();
      clientX=rect.left+rect.width/2;
    }
    const x=Math.max(0,Math.min(clientX-bounds.left,bounds.width));
    if(label.textContent!==span.dataset.date)label.textContent=span.dataset.date;
    marker.hidden=false;
    const width=label.getBoundingClientRect().width,left=Math.max(0,Math.min(x-width/2,bounds.width-width));
    marker.style.setProperty('--tick-x',x+'px');
    label.style.left=left+'px';
    for(const {tick,start,end} of ticks){
      tick.classList.toggle('beneath-date',start<left+width+3 && end>left-3);
    }
  }
  function refresh(){
    if(pointer)show(document.elementFromPoint(pointer.x,pointer.y),pointer.x);
    else show(document.activeElement?.matches(':focus-visible')?document.activeElement:null);
  }
  for(const surface of [host,routeList]){
    surface.addEventListener('pointermove',e=>{
      if(e.pointerType==='touch')return;
      pointer={x:e.clientX,y:e.clientY};show(e.target,e.clientX);
    });
    surface.addEventListener('pointerleave',()=>{pointer=null;refresh();});
    surface.addEventListener('focusin',e=>{pointer=null;show(e.target);});
    surface.addEventListener('focusout',e=>{if(!pointer)show(e.relatedTarget);});
    surface.addEventListener('scroll',refresh,{passive:true});
  }
  return (axisPlot,onRoute)=>{
    plot=axisPlot;highlight=onRoute;
    ticks=Array.from(plot.children,tick=>({tick,start:tick.offsetLeft,end:tick.offsetLeft+tick.offsetWidth}));
    plot.append(marker);refresh();
  };
}
function renderAtlas(){
  // At very small scales a date band stays legible even when thousands of scenes project onto one pixel.
  const w=cam.w,x0=cam.worldAt(0),x1=cam.worldAt(w);
  const pct=x=>cam.screenX(x)/w*100;
  const key=[cam.x,cam.z,w,cam.h,dirOpen,filter?.id].join(':');
  if(atlasDay===key)return;atlasDay=key;
  const oldScroll=dirOpen?routeList.scrollTop:atlas.scrollTop;const fragment=document.createDocumentFragment();
  const axis=el('div','atlas-axis');
  const ap=el('div','axis-plot');axis.append(ap);fragment.append(axis);
  const split=pct(map.bookBoundary),bothBooks=split>0 && split<100;
  let last=-100;const labelWidth=80/Math.max(40,atlas.clientWidth)*100;
  for(const day of map.days){
    const x=pct(day.x);if(x<0||x>97||x-last<labelWidth)continue;
    if(bothBooks && x>split-labelWidth && x<split+labelWidth*1.5)continue;
    const t=el('span','',day.name);t.style.left=x+'%';ap.append(t);last=x;
  }
  if(bothBooks){
    const seam=el('span','atlas-seam','After Story');seam.style.left=split+'%';ap.append(seam);
  }
  const body=el('div','atlas-tracks'),canvas=el('canvas','atlas-crossings'),rows=new Map(),groups=new Map();
  body.style.setProperty('--book-split',Math.max(0,Math.min(100,split))+'%');
  canvas.hidden=true;canvas.setAttribute('aria-hidden','true');body.append(canvas);fragment.append(body);

  for(const routes of routeSlots){
    const r=el('div','atlas-row');
    r.hidden=!routes.some(route=>route.after?split<100:split>0);
    const plot=el('div','span-plot');r.append(plot);
    for(const route of routes){
      const book=bookKey(route.after);r.dataset[book]=route.id;
      if(route.spine)r.classList.add(book+'-spine');
      const group=el('div','atlas-route');
      group.dataset.route=route.id;group.style.setProperty('--route',route.color);
      groups.set(route.id,group);plot.append(group);
      let named=false;
      for(const span of route.spans){
        if(span.last.x+CARD/2<x0||span.first.x>x1)continue;
        const lo=Math.max(0,pct(span.first.x)),hi=Math.min(100,pct(span.last.x+CARD/2));
        const enter=()=>chooseRoute(route,span.first.x>=x0?span.first:
          route.nodes.find(n=>n.day===span.first.day && n.x>=x0) || span.last);
        const t=button(route.spine?'atlas-span spine-span':'atlas-span',null,enter);t.title=route.name+' · '+span.first.day.name;
        t.setAttribute('aria-label',bookTitle(route.after)+' · '+t.title);t.dataset.book=book;t.dataset.date=span.first.day.name;
        t.style.left=lo+'%';t.style.width=(hi-lo)+'%';group.append(t);
        if(!named){
          // Shrink the leading space when the name would run into the next book or off screen.
          const start=route.after?Math.max(0,split):0,end=route.after?100:Math.min(100,split);
          const band=el('div','atlas-name-band');
          band.style.left=start+'%';band.style.right=(100-end)+'%';
          band.style.setProperty('--indent',((lo-start)/Math.max(.001,end-start)*100)+'%');
          const label=button('atlas-name',route.name,enter);
          label.dataset.book=book;
          label.dataset.route=route.id;label.title=t.title;label.setAttribute('aria-label',t.getAttribute('aria-label'));
          band.append(label);group.append(band);named=true;
        }
      }
      if(route===current.route&&current.x>=x0&&current.x<=x1){
        const m=el('i','atlas-current');m.title='当前位置';m.style.left=pct(current.x)+'%';plot.append(m);
      }
      rows.set(route,r);
    }
    r.dataset.route=r.dataset[legendBook]||'';body.append(r);
  }
  let highlighted;
  function transfers(routeId){
    if(highlighted===routeId)return;
    groups.get(highlighted)?.classList.remove('is-focused');
    groups.get(routeId)?.classList.add('is-focused');
    highlighted=routeId;
    canvas.hidden=!routeId;
    body.classList.toggle('has-route-focus',Boolean(routeId));
    if(routeId)atlasTransfers(canvas,rows,x0,x1,map.routes.find(r=>r.id===routeId));
  }
  atlas.replaceChildren(fragment);atlas.scrollTop=oldScroll;mountAtlasHover(ap,transfers);
}
function renderLibrary(){
  const key=filter?.id||'all';
  if(key===libraryKey)return;
  libraryKey=key;
  const host=$('#passages'),fragment=document.createDocumentFragment();
  let day=null,grid,count=0;
  for(const section of map.sections){
    const parts=section.parts.filter(p=>onRoute(p.first,filter));
    if(!parts.length)continue;
    count++;
    const n=parts[0].first;
    if(day!==n.day){
      day=n.day;const section=el('section','passage-day');
      section.append(el('h2','',(n.route.after?'After Story · ':'')+day.name));
      grid=el('div','passage-grid');section.append(grid);fragment.append(section);
    }
    const b=button('passage-card',null,()=>{library=false;endpoint(n);showDetails(n);});b.dataset.book=bookKey(n.route.after);
    const img=el('img');img.alt='';img.loading='lazy';img.src=picture(section.scene);b.append(img);
    const body=el('span','passage-copy');
    body.append(el('strong','',section.scene.title));b.title=section.scene.title;
    if(parts.length>1)body.append(el('small','part-count',parts.length+' 个共通入口'));
    else if(parts[0].nodes.length>1)body.append(el('small','part-count',parts[0].nodes.length+' 个连续节点'));
    const together=new Set(parts.flatMap(p=>p.together));
    const boundary=direction=>new Set(parts.flatMap(p=>[...p[direction].keys()].filter(r=>!p.together.length||r!==p.first.route)));
    for(const [label,where] of [['共有',together],['汇入',boundary('incoming')],['通往',boundary('outgoing')]]){
      if(!where.size)continue;
      const row=el('span','passage-routes');row.append(el('small','',label));
      for(const route of where){
        const r=el('span','route-name',route.name);r.style.setProperty('--route',route.color);row.append(r);
      }
      body.append(row);
    }
    b.append(body);grid.append(b);
  }
  if(!count)fragment.append(el('p','empty-passages','这条路线暂未找到多线共通段。'));
  host.replaceChildren(fragment);host.scrollTop=0;
  $('#browsing').textContent=(filter?filter.name+' · ':'')+count+' 个场景';
}
function render(){
  if(!cam)return;
  const w=cam.w,h=cam.h,z=cam.z;
  const percent=z<.01?(100*z).toFixed(z<.001?2:1):Math.round(100*z);
  $('#scale').textContent=percent+'%';$('#out').disabled=z<=cam.minimum()+1e-9;$('#in').disabled=z>=2;
  for(const [r,b] of dirs)b.setAttribute('aria-pressed',String(r===filter));
  $('#all').setAttribute('aria-pressed',String(!filter));
  const overview=!library && z<ATLAS_Z;
  const left=cam.worldAt(0),right=cam.worldAt(w);
  routeList.classList.toggle('both-books',overview && left<map.bookBoundary && right>map.bookBoundary);
  if(library||overview){hoverNode=null;hovered=null;focusedOption=null;}
  if(z<DETAIL_Z){hovered=null;focusedOption=null;}
  const trail=library||overview?null:currentTrace();
  const legend=$('#trace-key');
  legend.hidden=!trail || !!trail.row;
  legend.classList.toggle('isolated',!!trail && !trail.edges.size);
  $('.hints').hidden=!legend.hidden;
  document.querySelector('.body').classList.toggle('library',library);
  $('#shared-view').setAttribute('aria-pressed',String(library));
  $('#shared-view').textContent=library?'返回路线图':'共通段落';
  const wholeMap=overview && z<=cam.minimum()+1e-9 && cam.x>=-1 && cam.x+map.width*z<=w+1;
  $('#fit').setAttribute('aria-pressed',String(wholeMap));
  $('#passages').hidden=!library;
  atlas.hidden=!overview;tracks.hidden=overview||library;nodesLayer.hidden=overview||library;
  $('#scale').disabled=library;$('#out').disabled=library||z<=cam.minimum()+1e-9;$('#in').disabled=library||z>=2;
  if(library||overview)$('#spine-label').hidden=true;
  if(library){
    renderMinimap(false);$('#day').textContent='共通段落';renderLibrary();viewMode='library';return;
  }
  if(right<map.bookBoundary)setLegend(false);
  else if(left>=map.bookBoundary)setLegend(true);
  const centerX=cam.worldAt(w/2);
  const day=map.days.findLast(d=>d.x<=centerX)||map.days[0];
  $('#day').textContent=overview?'路线总览':day.name;
  $('#browsing').textContent=filter?filter.name:'';
  if(overview){
    if(viewMode!=='overview'){nodesLayer.replaceChildren();rendered.clear();}
    viewMode='overview';renderAtlas();renderMinimap(!wholeMap);return;
  }
  renderMinimap(true);viewMode='graph';atlasDay='';drawLines(trail);
  const onScreen=new Set(),cards=[];
  if(z>=DETAIL_Z){
    for(const n of map.nodes){
      if(!visibleNode(n))continue;
      const [x,y]=cam.point(n),[nw,nh]=dims(n,z);
      if(x+nw/2<0||x-nw/2>w||y+nh/2<-24||y-nh/2>h)continue;
      cards.push({n,x,y,nw,nh,mode:'card'});
    }
  }
  for(const {n,x,y,nw,nh,mode} of z<DETAIL_Z?overviewNodes(w,h,z,trail):cards){
    onScreen.add(n);
    let e=rendered.get(n);
    if(e?.dataset.mode!==mode){e?.remove();e=nodeView(n,mode);nodesLayer.append(e);rendered.set(n,e);}
    const source=trail?.source===n, target=trail && !source && trail.nodes.has(n);
    e.className=['node',mode,n.options.length&&mode!=='sample'?'choice':'',n.passage?.shared?'shared':'',n.returns.length?'rejoin':'',n.route.spine?'spine-node':'',source&&!trail.row?'trace-source':'',target?'trace-target':'',n===current?'is-current':'',n===chosen?'is-selected':'',trail ? (source||target?'':'muted') : (!onRoute(n,filter)?'muted':'')].filter(Boolean).join(' ');
    if(target)e.style.setProperty('--trace',trail.color || (trail.downstream.has(n)?downstreamColor:upstreamColor));
    if(mode==='card' && n.options.length){
      e.style.setProperty('--header-height',CHOICE_HEADER*z+'px');
      for(const opt of e.querySelectorAll('.answer')){
        const row=n.rows.find(r=>r.index===Number(opt.dataset.option));
        opt.classList.toggle('traced',row===trail?.row);opt.setAttribute('aria-pressed',String(row===pinned));
      }
    }
    e.style.left=(x-nw/2)+'px';e.style.top=(y-nh/2)+'px';e.style.width=nw+'px';e.style.height=nh+'px';e.style.fontSize=Math.min(24,Math.max(12,mode==='sample'?13:16*z))+'px';
    const f=e.querySelector('.fold');if(f){f.textContent=folded.has(n)?'+':'−';f.setAttribute('aria-label',folded.has(n)?'展开分支':'收起分支');}
  }
  for(const [n,e] of rendered)if(!onScreen.has(n)){
    if(hoverNode===n || hovered?.source===n || focusedOption?.source===n){
      if(hoverNode===n)hoverNode=null;
      if(hovered?.source===n)hovered=null;
      if(focusedOption?.source===n)focusedOption=null;
      cam.update();
    }
    e.remove();rendered.delete(n);
  }
}
// The atlas maps dates into its plot (beside the route names). Cards and
// compact stops use the whole stage, and their sizes change at different rates.
function atlasFraction(clientX){
  const plot=atlas.querySelector('.axis-plot').getBoundingClientRect();
  return (clientX-plot.left)/plot.width;
}
// Atlas rows are fixed screen positions. On entering the graph, get the
// vertical coordinate from a scene at the pointed date, including in empty rows.
function anchorGraphAt(worldX,x,y,routeId){
  const z=cam.z;
  cam.x=x-worldX*z;
  const left=-cam.x/z,right=(cam.w-cam.x)/z;
  const route=map.routes.find(r=>r.id===routeId);
  const local=route?.nodes.filter(n=>n.x>=left && n.x<=right && visibleNode(n));
  let anchor,anchorY=0,distance=Infinity;
  const candidates=local?.length?local:map.nodes;
  for(const n of candidates){
    if(!visibleNode(n))continue;
    const dx=Math.abs(n.x-worldX),ny=z>=DETAIL_Z?n.y:n.stop.y;
    if(dx<distance || (dx===distance && Math.abs(ny)<Math.abs(anchorY))){
      anchor=n;anchorY=ny;distance=dx;
    }
  }
  if(!anchor)return;
  const [width,height]=z>=DETAIL_Z?dims(anchor,z):sampleSize(z);
  const top=$('.map-heading').offsetHeight;
  const padX=Math.min(width/2,cam.w/2),padY=Math.min(height/2,(cam.h-top)/2);
  const sx=cam.screenX(anchor.x);
  if(sx<0 || sx>cam.w)cam.x+=Math.max(padX,Math.min(cam.w-padX,sx))-sx;
  cam.y=Math.max(top+padY,Math.min(cam.h-padY,y))-anchorY*z;
}
// Sparse dates and the switch from compact stops to full cards can leave
// the pointer over a gap. Keep its exact projection while any scene is in view.
function recoverEmptyGraph(x,y){
  const z=cam.z,detail=z>=DETAIL_Z,top=$('.map-heading').offsetHeight;
  const halfWidth=detail?CARD*z/2:0;
  const occupied=map.nodes.some(n=>{
    const sx=cam.x+n.x*z;
    if(sx+halfWidth<4 || sx-halfWidth>cam.w-4 || !visibleNode(n))return false;
    const sy=cam.y+(detail?n.y:n.stop.y)*z;
    const halfHeight=detail?cardHeight(n)*z/2:0;
    return sy+halfHeight>=top+4 && sy-halfHeight<=cam.h-4;
  });
  if(!occupied)anchorGraphAt(cam.worldAt(x),x,y);
}
function zoomAtCenter(z){
  const rect=stage.getBoundingClientRect();
  zoomAt(z,rect.left+rect.width/2,rect.top+rect.height/2);
}
function wheelZoom(e){
  if(library || e.target.closest('.map-heading'))return;
  e.preventDefault();
  const unit=e.deltaMode===1?16:e.deltaMode===2?cam.h:1;
  legendAt(e);
  zoomAt(cam.z*Math.exp(-e.deltaY*unit*.0016),e.clientX,e.clientY);
}
function zoomAt(z,clientX,clientY){
  cam.flush();
  const next=cam.limit(z);
  if(next===cam.z)return;
  const hit=document.elementFromPoint(clientX,clientY);
  const stageRect=stage.getBoundingClientRect();
  const x=clientX-stageRect.left,y=clientY-stageRect.top;
  const fromAtlas=cam.z<ATLAS_Z,toAtlas=next<ATLAS_Z,zoomingIn=next>cam.z;
  const pointedX=cam.worldAt(fromAtlas?atlasFraction(clientX)*cam.w:x);
  const worldX=fromAtlas?Math.max(0,Math.min(map.days.at(-1).end,pointedX)):pointedX;
  const card=hit?.closest('#nodes .node');
  const node=card && map.byId.get(card.dataset.id);
  const rect=card?.getBoundingClientRect();
  wheelAnchor=node && next<DETAIL_Z && !toAtlas?{node,mode:card.dataset.mode==='dot'?'dot':'sample'}:null;
  cam.zoom(next,x,y);
  if(!fromAtlas && toAtlas)cam.flush();
  if(toAtlas){
    cam.x=atlasFraction(clientX)*cam.w-cam.axis.project(worldX,next)*next;
    cam.y=cam.h/2;
    if(!fromAtlas && node && !dirOpen){
      const routeRow=atlas.querySelector(`.atlas-row[data-${bookKey(node.route.after)}="${node.route.id}"]`).getBoundingClientRect();
      atlas.scrollTop+=routeRow.top+routeRow.height/2-clientY;
    }
  }else if(node){
    // Hold the exact spot in the on-screen card, including off-centre hits.
    const [width,height]=next>=DETAIL_Z?dims(node,next):wheelAnchor.mode==='dot'?[14,14]:sampleSize(next);
    const dx=((clientX-rect.left)/rect.width-.5)*width;
    const dy=((clientY-rect.top)/rect.height-.5)*height;
    const worldY=next>=DETAIL_Z?node.y:node.stop.y;
    cam.x=x-node.x*next-dx;
    cam.y=y-worldY*next-dy;
  }else if(fromAtlas){
    anchorGraphAt(worldX,x,y,hit?.closest('.atlas-route')?.dataset.route);
  }else if(zoomingIn){
    recoverEmptyGraph(x,y);
  }
  cam.update();
}
function keys(e){
  if(e.key==='Escape'){
    if(!$('#details').hidden){hideDetails();cam.update();}
    else if(library)setLibrary(false);
    else if(isSmall()&&dirOpen)setDir(false);
    else location.href=$('.back').href;
    e.preventDefault();return;
  }
  if(library || e.target.closest('.answer,.fold,.map-heading,#navigator') || (e.target.closest('button,a')&&!stage.contains(e.target)))return;
  const n=chosen||current;
  if(e.key==='Enter'){e.preventDefault();entry(n);return;}
  if(e.key===' '){e.preventDefault();showDetails(n);return;}
  if(!e.key.startsWith('Arrow'))return;
  e.preventDefault();let next;
  if(e.key==='ArrowLeft')next=n.ins.map(e=>e.a).find(visibleNode);
  if(e.key==='ArrowRight'&&!folded.has(n))next=n.outs.map(e=>e.b).find(visibleNode);
  if(e.key==='ArrowUp'||e.key==='ArrowDown'){
    const siblings=[...new Set(n.ins[0]?.a.outs.map(e=>e.b).filter(visibleNode)||[])];
    const at=siblings.indexOf(n);if(at>=0)next=siblings[at+(e.key==='ArrowUp'?-1:1)];
  }
  if(next){if(filter)filter=next.route;endpoint(next);}
}
async function json(url){
  const res=await fetch(url,{cache:'no-cache'});if(!res.ok)throw Error(res.status);return res.json();
}
async function init(){
  const [raw,progress]=await Promise.all([json(new URL('graph',api)),json(new URL('progress',api))]);
  map=buildGraph(raw, {
    routeInk:key=>theme.getPropertyValue('--line-'+key).trim(),
    choiceInks:theme.getPropertyValue('--choice-inks').trim().split(/\s+/),
  });
  bookmark=progress;current=map.byId.get(progress.current)||map.start;chosen=current;
  seen=new Set(progress.visited);active=new Set(progress.path.slice(1).map((id,i)=>progress.path[i]+'|'+id));
  $('#saved-route').textContent=(current.route.after?'After Story':'学园篇')+' · '+current.route.name;
  $('#saved-place').textContent=current.day.name+' · '+caption(current.title)+(progress.answer?' · 上次选择「'+progress.answer+'」':'');
  $('#counts').textContent='全部 '+map.nodes.length.toLocaleString('zh-CN')+' 个节点　·　已走过 '+seen.size;
  setLegend(current.route.after);directory();toolbar();cam=new Camera(stage,map,render);
  const navigatorPanel=$('#navigator');
  renderMinimap=createMinimap(navigatorPanel,cam,atlas,routeSlots,worldX=>{
    wheelAnchor=null;
    if(cam.z>=ATLAS_Z)recoverEmptyGraph(cam.w/2,cam.h/2);
    setLegend(worldX>=map.bookBoundary);
  });
  navigatorPanel.addEventListener('wheel',wheelZoom,{passive:false});
  cam.focus(current);$('#loading').hidden=true;
  let restore;
  try{restore=JSON.parse(sessionStorage.getItem('timeline-design-view'));if(restore?.url!==location.search || restore?.layout!==2)restore=null;}catch{}
  if(restore && restore.current===current.id){
    library=!!restore.library;
    filter=map.routes.find(r=>r.id===restore.filter)||null;chosen=map.byId.get(restore.chosen)||current;
    for(const id of restore.folded||[])if(map.byId.has(id))folded.add(map.byId.get(id));
    visible=map.visible(folded);setDir(restore.directory);cam.z=Math.min(2,Math.max(cam.minimum(),restore.z));cam.x=restore.x;cam.y=restore.y;
    if(!restore.weightedAtlas && cam.z<ATLAS_Z){
      if(cam.z<=cam.minimum()+1e-9)cam.fit();
      else cam.x=cam.w/2-cam.axis.project((cam.w/2-restore.x)/restore.z,cam.z)*cam.z;
    }
    setLegend(restore.legendBook?restore.legendBook==='after':chosen.route.after);
    if(restore.details)showDetails(chosen);
    if(!library && cam.z>=ATLAS_Z)recoverEmptyGraph(cam.w/2,cam.h/2);
    cam.update();
  }
  const params=new URLSearchParams(location.search);
  if(!restore && !params.has('view') && !params.has('node'))cam.zoom(.54,...cam.point(current),current);
  if(!restore && params.get('view')==='shared')library=true;
  if(!restore && params.get('view')==='all') cam.fit();
  const linked=map.byId.get(params.get('node'));
  if(linked && !restore){
    endpoint(linked);
    const scale=Number(params.get('zoom'));
    if(scale>0)cam.zoom(scale,...cam.point(linked),linked);
  }
  for(const event of ['pointermove','pointerdown','pointerup','focusin'])stage.addEventListener(event,legendAt,true);
  stage.addEventListener('wheel',wheelZoom,{passive:false});
  document.addEventListener('pointerdown',()=>{wheelAnchor=null;});
  stage.addEventListener('click',e=>{if(!library && !e.target.closest('button,.node,.atlas-row')){hideDetails();stage.focus({preventScroll:true});cam.update();}});
  window.addEventListener('keydown',keys);
  const saveView=()=>{try{sessionStorage.setItem('timeline-design-view',JSON.stringify({layout:2,weightedAtlas:true,url:location.search,library,legendBook,current:current.id,chosen:chosen.id,filter:filter?.id,x:cam.x,y:cam.y,z:cam.z,directory:dirOpen,details:!$('#details').hidden,folded:[...folded].map(n=>n.id)}));}catch{}};
  window.addEventListener('pagehide',saveView);
  let version=JSON.stringify(await json(new URL('version',api)));
  setInterval(async()=>{try{const v=JSON.stringify(await json(new URL('version',api)));if(v!==version){saveView();location.reload();}}catch{}},1600);
}
init().catch(()=>{
  const msg=$('#loading');msg.textContent='无法读取本地剧情数据。';
  if(location.port!=='4180'){const a=el('a','','打开时间线前端');a.href='http://127.0.0.1:4180/timeline/';msg.append(document.createElement('br'),a);}
  else msg.append(button('','重新加载',()=>location.reload()));
});
