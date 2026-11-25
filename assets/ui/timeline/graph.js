import {placeRoutes,layoutDay,routeOverview} from './route-layout.js';
import {cardHeight,layoutConnections,sharedPassages,passageSections} from './branches.js';

// The graph is always the game's full catalogue. Display coordinates never change its topology.
const definitions = [
  ['common','共通线','#866136'], ['main','主线','#866136'], ['nagisa','古河渚线','#aa5861'],
  ['kotomi','一之濑琴美线','#7463a6'], ['fuko','伊吹风子线','#388476'],
  ['tomoyo','坂上智代线','#4e75a1'], ['ryou','藤林椋线','#8d619b'], ['sisters','藤林姐妹共通段','#825e90'],
  ['kyou','藤林杏线','#a75287'], ['yukine','宫泽有纪宁线','#96713f'], ['misae','相乐美佐枝线','#64805a'],
  ['mei','春原芽衣线','#af754e'], ['kappei','胜平线','#4a8097'], ['sunohara','春原阳平线','#947332'],
  ['yukimura','幸村线','#817658'], ['akio','古河秋生线','#9a6449'], ['sanae','古河早苗线','#a26478'],
  ['yoshino','芳野祐介线','#527d89'], ['fantasy','幻想世界','#696a9b'], ['gamebook','游戏书','#817b49'],
  ['fuko-prank','风子恶作剧','#488b7e'], ['baseball','棒球赛','#967936'],
  ['true-ending','真结局','#927437'], ['epilogue','尾声','#6d815c']
];
const order = new Map(definitions.map(([id], i) => [id,i]));
const matching = definitions.map(([id])=>id).sort((a,b)=>b.length-a.length);
export const COLUMN = 324, LANE = 182, CARD = 222;

export function dayName(date) {
  if (date === 'prologue') return '序章';
  if (date.startsWith('after-')) return '第 '+Number(date.slice(6))+' 节';
  return Number(date.slice(0,2))+'月'+Number(date.slice(2))+'日';
}
export function caption(title) {
  return title.split(' · ').map(s=>s.trim()).filter(Boolean).at(-1) || title;
}
function routeFor(n, scene) {
  const [source,sub] = n.entry_message.split('.');
  const tags = scene?.route_tags || n.route_tags || [];
  const after = n.date.startsWith('after-');
  let key = source.startsWith('chapter') ? sub : source;
  if (source === 'after-story') key = ['epilogue','true-ending'].find(t=>tags.includes(t)) || 'main';
  else if (source === 'school-ending') key = ['kappei','yukine'].find(t=>tags.includes(t)) || 'common';
  else if (tags.includes('baseball')) key = 'baseball';
  else if (key === 'ryou' && n.date === '0517') key = 'kyou';
  else if (key === 'ryou' && tags.includes('kyou')) key = 'sisters';
  const style = matching.find(t=>key===t || key?.startsWith(t+'-') || (t==='fuko-prank' && key?.startsWith(t)));
  return [after, style || (after ? 'main' : 'common')];
}
export function buildGraph(raw, {routeInk, choiceInks} = {}) {
  const nodes = raw.nodes.map((n,i)=>({...n,i,outs:[],ins:[],col:0,options:n.options || []}));
  const byId = new Map(nodes.map(n=>[n.id,n]));
  const scenes = new Map(nodes.filter(n=>!n.options.length).map(n=>[n.entry_message,n]));
  const families = new Map(), dates = new Map();
  for (const n of nodes) {
    const [after,key] = routeFor(n,scenes.get(n.entry_message));
    const id = (after?'after':'school')+'/'+key;
    if (!families.has(id)) {
      const [,name,defaultInk]=definitions[order.get(key)];
      const color=routeInk?.(key) || defaultInk;
      families.set(id,{id,key,name,color,after,nodes:[],spans:[]});
    }
    n.route=families.get(id); n.route.nodes.push(n);
    if (!dates.has(n.date)) dates.set(n.date,{key:n.date,name:dayName(n.date),nodes:[]});
    n.day=dates.get(n.date); n.day.nodes.push(n);
  }
  const routes=[...families.values()].sort((a,b)=>a.after-b.after || order.get(a.key)-order.get(b.key));
  routes.forEach((r,i)=>r.index=i);
  const spatialRoutes=placeRoutes(routes);
  const spineRuns=[];
  const edges=raw.links.map(e=>{
    const a=byId.get(e.source), b=byId.get(e.target), option=a.options.findIndex(o=>o.id===e.option_id);
    const edge={a,b,option}; a.outs.push(edge); b.ins.push(edge); return edge;
  });
  for(const n of nodes){
    // Use all exits, including hidden routes and possible script endings.
    n.continuation=n.kind==='scene' && !n.can_end && n.outs.length===1 && n.outs[0].option===-1 ? n.outs[0] : null;
    n.enters=n.ins.filter(e=>e.a.route!==n.route && e.a.route.after===n.route.after && e.a.route.spine);
    n.returns=n.route.spine?n.ins.filter(e=>!e.a.route.spine && e.a.route.after===n.route.after):[];
  }
  nodes.forEach(n=>n.outs.sort((a,b)=>a.option-b.option || a.b.i-b.b.i));
  const dayRank=d=>d.key==='prologue'?0:d.key.startsWith('after-')?2:1;
  const days=[...dates.values()].sort((a,b)=>dayRank(a)-dayRank(b)||a.key.localeCompare(b.key));
  const marks=new Uint8Array(nodes.length);
  let x=0, height=LANE;
  for (const day of days) {
    const sorted=[];
    for (const n of day.nodes) {
      if (marks[n.i]) continue;
      marks[n.i]=1;
      const stack=[[n,0]];
      while (stack.length) {
        const item=stack.at(-1), u=item[0];
        if (item[1]===u.outs.length) {stack.pop(); sorted.push(u); continue;}
        const v=u.outs[item[1]++].b;
        if (v.day===day && !marks[v.i]) {marks[v.i]=1;stack.push([v,0]);}
      }
    }
    for (const u of sorted.reverse()) {
      marks[u.i]=2;
      for (const {b} of u.outs) if(b.day===day && marks[b.i]!==2) b.col=Math.max(b.col,u.col+1);
    }
    const levels=[];
    for (const n of day.nodes) (levels[n.col] ??=[]).push(n);
    const layout=layoutDay(levels,spatialRoutes,x,COLUMN,LANE-132,cardHeight);
    spineRuns.push(...layout.spineRuns);
    height=Math.max(height,2*(layout.extent+24));
    day.x=x; day.end=x+(levels.length-1)*COLUMN; x=day.end+COLUMN+120;
  }
  for(const r of routes) {
    r.nodes.sort((a,b)=>a.x-b.x||a.i-b.i);
    for(const n of r.nodes) {
      const span=r.spans.at(-1);
      if(span?.first.day===n.day) span.last=n;
      else r.spans.push({first:n,last:n});
    }
  }
  layoutConnections(nodes,edges,CARD,COLUMN,choiceInks);
  const passages=sharedPassages(nodes,routes);
  const firstAfter=days.findIndex(day=>day.nodes[0].route.after);
  const bookBoundary=firstAfter<0?Infinity:firstAfter===0?-Infinity:(days[firstAfter].x+days[firstAfter-1].end)/2;
  const roots=nodes.filter(n=>!n.ins.length);
  const start=byId.get(raw.entry_nodes.school), after=byId.get(raw.entry_nodes['after-story']);
  return {nodes,edges,days,routes,spatialRoutes,bookBoundary,spineRuns,overview:routeOverview(nodes,edges),sections:passageSections(passages,byId),byId,start,after,roots:[...new Set([start,after,...roots])],width:days.at(-1).end+CARD,height,
    visible(folds) {
      if (!folds.size) return null;
      const seen=new Set(), queue=[...this.roots];
      for(let i=0;i<queue.length;i++) {
        const n=queue[i]; if(seen.has(n))continue;
        seen.add(n); if(!folds.has(n))for(const e of n.outs)queue.push(e.b);
      }
      return seen;
    }
  };
}
