// Bake the same route layout the interactive browser preview uses. Only the resulting
// map travels in the game executable; no web server or JavaScript runtime is needed to play.
import fs from 'node:fs';
import {buildGraph} from '../assets/ui/timeline/graph.js';
import {AtlasAxis} from '../assets/ui/timeline/viewport.js';
import {traceOption} from '../assets/ui/timeline/branches.js';

const read=path=>JSON.parse(fs.readFileSync(path,'utf8'));
const raw=read('assets/story/timeline.json');
const endings=new Set(read('assets/direction/opening.json').terminal_messages);
const lines=new Map(read('assets/story/opening.json').nodes.map(n=>[n.id,n.alternatives]));
const scenes=new Set(raw.nodes.filter(n=>n.kind==='scene').map(n=>n.entry_message));
for(const node of raw.nodes){
  if(node.kind!=='scene')continue;
  const pending=new Set([node.entry_message]);
  for(const message of pending){
    if(endings.has(message)){node.can_end=true;break;}
    for(const next of lines.get(message))if(!scenes.has(next))pending.add(next);
  }
}
// Read the approved timeline inks and date spacing from the frontend.
const css=fs.readFileSync('assets/ui/timeline/timeline.css','utf8');
const tokens=new Map([...css.matchAll(/--([\w-]+)\s*:\s*([^;{}]+);/g)].map(m=>[m[1],m[2].trim()]));
const routeInk=key=>{
  const value=tokens.get('line-'+key);
  return value?.startsWith('var(')?tokens.get(value.slice(6,-1)):value;
};
const map=buildGraph(raw,{routeInk,choiceInks:tokens.get('choice-inks').split(/\s+/)});
const axis=new AtlasAxis(map);
const rgb=hex=>hex.slice(1).match(/../g).map(s=>parseInt(s,16));
const ids=items=>Array.from(items,n=>n.i);
const edges=new Map(map.edges.map((e,i)=>[e,i]));
const edgeIds=items=>Array.from(items,e=>edges.get(e));
const days=new Map(map.days.map((day,i)=>[day,i]));
const passages=map.sections.flatMap(s=>s.parts);
const parts=new Map(passages.map((p,i)=>[p,i]));
const layout={
  nodes:raw.nodes, start:map.start.i, after_start:map.after.i, roots:ids(map.roots),
  width:map.width,height:map.height,boundary:map.bookBoundary,
  routes:map.routes.map(r=>({after:r.after,name:r.name,ink:rgb(r.color),rank:r.rank,
    nodes:ids(r.nodes),spans:r.spans.map(s=>[s.first.i,s.last.i])})),
  directory:[false,true].map(after=>map.spatialRoutes.filter(r=>r.after===after).map(r=>r.index)),
  route_ids:map.nodes.map(n=>n.route.index),
  days:map.days.map((d,i)=>({name:d.name,x:d.x,weighted:axis.weighted[i]})),
  points:map.nodes.map(n=>({x:n.x,y:n.y,group:days.get(n.day),stop:n.stop.i,
    enters:ids(n.enters.map(e=>e.a)),returns:ids(n.returns.map(e=>e.a)),passage:parts.get(n.passage),
    related:[...n.passage.routes].map(r=>r.index),next:edges.get(n.continuation),rows:(n.rows||[]).map(r=>{
      const trail=traceOption(r);
      return {option:r.index,ink:rgb(r.color),targets:ids(r.targets),nodes:ids(trail.nodes),
        edges:edgeIds(trail.edges),returns:ids(trail.returns)};
    })})),
  edges:map.edges.map(e=>({from:e.a.i,to:e.b.i,option:e.option<0?null:e.option,
    ink:e.branch?rgb(e.branch.color):null,points:e.points,adjacent:e.b.gridCol===e.a.gridCol+1})),
  stops:map.overview.stops.map(s=>({x:s.x,y:s.y,nodes:ids(s.nodes)})),
  connections:map.overview.connections.map(c=>({from:c.a.i,to:c.b.i,edges:edgeIds(c.edges)})),
  spines:map.spineRuns.map(s=>[s.first,s.last,s.route.index]),
  passages:passages.map(p=>({nodes:ids(p.nodes),incoming:ids(p.incoming.values()),outgoing:ids(p.outgoing.values()),together:p.together.map(r=>r.index)})),
  sections:map.sections.map(s=>({scene:s.scene.i,parts:s.parts.map(p=>parts.get(p))})),
};
fs.writeFileSync(process.argv[2], JSON.stringify(layout));
