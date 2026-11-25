// Read from top to bottom. The school placement keeps its frequent common-line
// junctions close, with related storylines on the same side across all dates.
const school = [
  'baseball','sunohara','mei','misae','kappei','kyou','sisters','ryou','yukine','tomoyo',
  'common',
  'kotomi','nagisa','fantasy','fuko','fuko-prank','yoshino','yukimura','gamebook'
];
const afterStory = ['sanae','akio','yoshino','main','kyou','fantasy','true-ending','epilogue'];
export const DETAIL_Z=.64;

export function placeRoutes(routes) {
  for(const route of routes) {
    const order=route.after?afterStory:school;
    const center=route.after?'main':'common';
    const index=order.indexOf(route.key);
    route.rank=(index<0?order.length:index)-order.indexOf(center);
    route.spine=route.key===center;
  }
  return [...routes].sort((a,b)=>a.after-b.after || a.rank-b.rank || a.index-b.index);
}

function junctionWeight(n) {
  const incoming=new Set(n.ins.map(e=>e.a.route)), outgoing=new Set(n.outs.map(e=>e.b.route));
  incoming.delete(n.route);outgoing.delete(n.route);
  return 4*incoming.size + 3*outgoing.size + Number(n.options.length>0);
}

function parentSlot(n) {
  let closest=null;
  for(const {a} of n.ins) {
    if(a.run===n.run && a.col<n.col && (!closest || a.col>closest.col)) closest=a;
  }
  return closest?.slot ?? 0;
}

function placeColumn(group, run) {
  for(const n of group) n.run=run;
  // Branch points and true returns have priority on the common axis. For parallel
  // alternatives, keep a continuation near its parent and break ties in script order.
  group.sort((a,b)=> (run.route.spine?junctionWeight(b)-junctionWeight(a):0)
    || Math.abs(parentSlot(a))-Math.abs(parentSlot(b)) || a.i-b.i);
  const slots=[0];
  for(let i=1;slots.length<group.length;i++) {
    slots.push(i);
    if(run.route.spine)slots.push(-i);
  }
  group.forEach((n,i)=>{
    const parent=parentSlot(n);
    if(i)slots.sort((a,b)=>Math.abs(a-parent)-Math.abs(b-parent) || Math.abs(a)-Math.abs(b));
    n.slot=slots.shift();
    run.heights.set(n.slot,Math.max(run.heights.get(n.slot)||0,run.cardHeight(n)));
    run.nodes.push(n);
  });
}

// Build one horizontal band per uninterrupted appearance. Vacant bands consume
// no space, but a route keeps its side and the same height throughout its run.
export function layoutDay(levels, spatialRoutes, startX, pitch, gap, cardHeight) {
  const latest=new Map(), byRoute=new Map();
  for(const [col,level] of levels.entries()) {
    const groups=new Map();
    for(const n of level) {
      n.x=startX+col*pitch;
      if(!groups.has(n.route))groups.set(n.route,[]);
      groups.get(n.route).push(n);
    }
    for(const [route,nodes] of groups) {
      let run=latest.get(route);
      if(!run || run.end<col-2) {
        run={route,first:col,end:col,heights:new Map(),nodes:[],cardHeight};
        latest.set(route,run);
        if(!byRoute.has(route))byRoute.set(route,[]);
        byRoute.get(route).push(run);
      }
      run.end=col;
      placeColumn(nodes,run);
    }
  }
  const top=levels.map(()=>0), bottom=levels.map(()=>0);
  const upperTracks=levels.map(()=>0), lowerTracks=levels.map(()=>0);
  const spineRuns=[];
  let extent=0;
  for(const route of [...spatialRoutes].sort((a,b)=>Math.abs(a.rank)-Math.abs(b.rank))) {
    for(const run of byRoute.get(route)||[]) {
      const sign=Math.sign(route.rank), boundary=sign<0?top:bottom;
      const tracks=sign<0?upperTracks:lowerTracks;
      const half=run.heights.get(0)/2;
      let axis=0;
      if(!route.spine) {
        // Keep the centre legible even when no common scenes occupy these columns.
        axis=sign*(Math.max(26,...boundary.slice(run.first,run.end+1))+gap+half);
        const track=1+Math.max(...tracks.slice(run.first,run.end+1));
        run.mapY=sign*track*182;
        tracks.fill(track,run.first,run.end+1);
      } else {
        run.mapY=0;
        spineRuns.push({first:startX+run.first*pitch,last:startX+run.end*pitch,route});
      }
      const centers=new Map([[0,axis]]);
      for(const direction of [-1,1]) {
        let outer=half;
        for(let slot=direction;run.heights.has(slot);slot+=direction) {
          const h=run.heights.get(slot);
          centers.set(slot,axis+(sign||1)*direction*(outer+gap+h/2));
          outer+=gap+h;
        }
      }
      for(const n of run.nodes) {
        n.y=centers.get(n.slot);
        const h=cardHeight(n)/2;
        extent=Math.max(extent,Math.abs(n.y)+h);
        top[n.col]=Math.max(top[n.col],h-n.y);
        bottom[n.col]=Math.max(bottom[n.col],h+n.y);
      }
    }
  }
  return {extent,spineRuns};
}

// At reading distance, simultaneous variants at the same point of one route share
// a stop. Every arc between stops has at least one corresponding script link.
export function routeOverview(nodes,edges) {
  const stops=new Map(), connections=new Map();
  for(const n of nodes) {
    const key=n.route.id+'@'+n.x;
    if(!stops.has(key))stops.set(key,{i:stops.size,x:n.x,y:n.run.mapY,route:n.route,nodes:[]});
    n.stop=stops.get(key);
    n.stop.nodes.push(n);
  }
  for(const s of stops.values()) {
    s.nodes.sort((a,b)=>junctionWeight(b)-junctionWeight(a) || Math.abs(a.slot)-Math.abs(b.slot) || a.i-b.i);
    s.first=s.nodes[0];
  }
  for(const e of edges) {
    const a=e.a.stop,b=e.b.stop;
    if(a===b)continue;
    const key=a.i+'/'+b.i;
    if(!connections.has(key))connections.set(key,{a,b,edges:[]});
    connections.get(key).edges.push(e);
  }
  return {stops:[...stops.values()],connections:[...connections.values()]};
}
