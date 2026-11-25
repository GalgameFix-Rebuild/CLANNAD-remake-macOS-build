// All geometry uses map coordinates. The DOM rows and the canvas share the same port positions.
export const CHOICE_HEADER = 68;
export const OPTION_HEIGHT = 42;
export function cardHeight(node) {
  return node.options.length ? CHOICE_HEADER + OPTION_HEIGHT * node.options.length : 132;
}

export function traceNode(source) {
  const nodes=new Set([source]),edges=new Set(),forwardEdges=new Set(),downstream=new Set();
  for(let edge=source.continuation;edge && !forwardEdges.has(edge);edge=edge.b.continuation){
    edges.add(edge);forwardEdges.add(edge);nodes.add(edge.b);downstream.add(edge.b);
  }
  // Start again at the hovered node. Walking back from its successors would
  // also pick up unrelated paths that merely join the story later.
  const upstream=new Set([source]);
  for(const n of upstream){
    for(const edge of n.ins){
      if(edge.a.continuation!==edge)continue;
      edges.add(edge);nodes.add(edge.a);upstream.add(edge.a);
    }
  }
  return {source,nodes,edges,forwardEdges,downstream};
}

// Follow the selected exit through a personal route until it rejoins the trunk
// or asks for another decision. A route with no scripted return simply ends.
export function traceOption(row) {
  if(row.trail)return row.trail;
  const edges=new Set(row.source.outs.filter(e=>e.branch===row));
  const nodes=new Set([row.source,...row.targets]),returns=new Set();
  if(row.source.route.spine){
    const queue=row.targets.filter(n=>!n.route.spine && n.route.after===row.source.route.after);
    for(let i=0;i<queue.length;i++){
      const n=queue[i];
      if(n.options.length)continue;
      for(const e of n.outs){
        const dest=e.b;
        if(dest.route!==n.route && dest.route!==row.source.route)continue;
        edges.add(e);
        if(dest.route.spine)returns.add(dest);
        else if(!nodes.has(dest))queue.push(dest);
        nodes.add(dest);
      }
    }
  }
  row.trail={source:row.source,row,color:row.color,edges,nodes,returns};return row.trail;
}

const defaultChoiceInks = ['#327c70', '#80619a', '#9b682e', '#486f9a', '#a14f72'];

function layoutOptions(node, choiceInks) {
  const rows = node.options.map((option,index) => {
    const targets = [...new Set(node.outs.filter(e => e.option === index).map(e => e.b))];
    return {option, index, source:node, targets, color:null, offset:0};
  });
  // At most five choices per menu. Minimize inversions of their actual destinations,
  // keeping script order for ties. The script's option IDs and outgoing edges stay intact.
  const cost = rows.map(row => rows.map(other => row.targets.reduce((sum, a) =>
    sum + other.targets.filter(b => a.y > b.y).length, 0)));
  let best = rows, bestScore = Infinity;
  function place(prefix, rest, score) {
    if (score >= bestScore) return;
    if (!rest.length) { best = prefix; bestScore = score; return; }
    for (const row of rest) {
      const added = prefix.reduce((sum, prev) => sum + cost[prev.index][row.index], 0);
      place([...prefix,row], rest.filter(r => r !== row), score + added);
    }
  }
  place([],rows,0);
  const reserved = new Set();
  for (const row of rows) {
    const routes = new Set(row.targets.map(t => t.route.color));
    if (routes.size !== 1) continue;
    const [color] = routes;
    if (!reserved.has(color)) { row.color=color; reserved.add(color); }
  }
  best.forEach((row,slot) => {
    if (!row.color) {
      row.color = choiceInks.find(color => !reserved.has(color));
      reserved.add(row.color);
    }
    row.offset = CHOICE_HEADER + (slot+.5)*OPTION_HEIGHT - cardHeight(node)/2;
  });
  for (const edge of node.outs) if (edge.option>=0) edge.branch = rows[edge.option];
  node.rows = best;
}

function distributeInlets(node) {
  if (!node.ins.length) return;
  const h = cardHeight(node), min=node.y-h/2+10, max=node.y+h/2-10;
  const sorted=[...node.ins].sort((a,b) => a.exitY-b.exitY || a.a.x-b.a.x || a.option-b.option);
  const spacing=Math.min(12,(max-min)/Math.max(1,sorted.length-1));
  let prev = min-spacing;
  sorted.forEach((edge,i) => {
    // A same-lane choice can enter straight at the height of its own row.
    const target=edge.branch ? edge.exitY : node.y;
    edge.inletY=Math.min(max-(sorted.length-i-1)*spacing,Math.max(min,prev+spacing,target));
    prev=edge.inletY;
  });
}

// Find a clear horizontal passage when an edge skips one or more columns.
// Only the two end gutters contain vertical segments.
function passage(columns, first, last, startY, endY) {
  const intervals=[];
  for (let col=first; col<=last; col++) {
    for(const n of columns[col]) {
      const extent=cardHeight(n)/2+12;
      intervals.push([n.y-extent,n.y+extent]);
    }
  }
  intervals.sort((a,b)=>a[0]-b[0]);
  const blocked=[];
  for(const item of intervals) {
    const prev=blocked.at(-1);
    if(prev && item[0]<=prev[1]) prev[1]=Math.max(prev[1],item[1]);
    else blocked.push(item);
  }
  const hit=blocked.find(([lo,hi])=>lo<endY && endY<hi);
  if(!hit) return endY;
  if(!blocked.some(([lo,hi])=>lo<startY && startY<hi)) return startY;
  return hit.reduce((a,b)=>Math.abs(startY-a)+Math.abs(endY-a)<=Math.abs(startY-b)+Math.abs(endY-b)?a:b);
}

export function layoutConnections(nodes, edges, width, pitch, choiceInks = defaultChoiceInks) {
  const cols = new Map();
  for(const n of nodes) {
    if(n.options.length) layoutOptions(n, choiceInks);
    if(!cols.has(n.x)) cols.set(n.x,[]);
    cols.get(n.x).push(n);
  }
  const columns=[...cols.entries()].sort((a,b)=>a[0]-b[0]).map(([,list],i)=>{
    list.forEach(n=>n.gridCol=i);
    return list;
  });
  for(const e of edges) e.exitY=e.a.y+(e.branch?.offset || 0);
  for(const n of nodes) distributeInlets(n);
  // Give outer branches the nearest turn: upward exits from top to bottom,
  // downward exits from bottom to top. Straight continuations use no elbow.
  for(const n of nodes) {
    const rising=n.outs.filter(e=>e.inletY<e.exitY).sort((a,b)=>a.inletY-b.inletY);
    const falling=n.outs.filter(e=>e.inletY>e.exitY).sort((a,b)=>b.inletY-a.inletY);
    for(const group of [rising,falling]) {
      const branches=[...new Set(group.map(e=>e.branch || e))];
      for(const e of group) e.turn=.16+.68*(branches.indexOf(e.branch || e)+1)/(branches.length+1);
    }
  }
  for(const e of edges) {
    const from=e.a.gridCol,to=e.b.gridCol;
    const gap=pitch-width, x0=e.a.x+width/2,x1=e.b.x-width/2;
    const bend=x0+gap*(e.turn??.5);
    const points=[[x0,e.exitY]];
    if(to===from+1) {
      if(e.exitY!==e.inletY) points.push([bend,e.exitY],[bend,e.inletY]);
    } else {
      const back=to<=from;
      const y=passage(columns,back?to:from+1,back?from:to-1,e.exitY,e.inletY);
      const endBend=x1-gap*.35;
      if(y!==e.exitY) points.push([bend,e.exitY],[bend,y]);
      if(y!==e.inletY) points.push([endBend,y],[endBend,e.inletY]);
    }
    points.push([x1,e.inletY]);
    e.points=points;
    e.top=Math.min(...points.map(p=>p[1]));e.bottom=Math.max(...points.map(p=>p[1]));
  }
}

// A passage is a real uninterrupted stretch of the common script. Only actual edges
// establish its route boundaries. A character tag or a matching background is insufficient.
export function sharedPassages(nodes, routes) {
  const common = n => n.route.key==='common' || n.route.key==='main';
  function continues(a,b) {
    return a && b && a!==b && a.day===b.day && a.route===b.route
      && !a.options.length && a.outs.length===1 && b.ins.length===1;
  }
  const passages=[];
  const heads=nodes.filter(n=>!continues(n.ins[0]?.a,n));
  for(const first of [...heads,...nodes]) {
    if(first.passage) continue;
    const part={first, nodes:[], incoming:new Map(), outgoing:new Map(), together:[]};
    let n=first;
    while(n && !n.passage) {
      part.nodes.push(n);n.passage=part;
      const next=n.outs[0]?.b;
      n=continues(n,next) ? next : null;
    }
    const last=part.nodes.at(-1);
    // Include short common lead-ins/lead-outs, stopping at the next independent choice or date.
    for(const [origin,back,found] of [[first,true,part.incoming],[last,false,part.outgoing]]) {
      const visited=new Set(part.nodes);
      const queue=[origin];
      for(let i=0;i<queue.length;i++) {
        for(const edge of (back?queue[i].ins:queue[i].outs)) {
          const other=back?edge.a:edge.b;
          if(visited.has(other) || other.route.after!==first.route.after) continue;
          visited.add(other);
          if(!common(other)) {
            if(!found.has(other.route)) found.set(other.route,other);
          } else if(common(first) && other.day===first.day && !other.options.length && (back?other.outs:other.ins).length===1) {
            queue.push(other);
          }
        }
      }
    }
    if(first.route.key==='sisters') {
      part.together=routes.filter(r=>r.after===first.route.after && (r.key==='ryou'||r.key==='kyou'));
    }
    part.shared=part.incoming.size>1 || (common(first) && part.outgoing.size>1) || part.together.length>1;
    part.routes=new Set([...part.incoming.keys(),...part.outgoing.keys(),...part.together]);
    if(part.shared) passages.push(part);
  }
  return passages.sort((a,b)=>a.first.x-b.first.x || a.first.y-b.first.y);
}

// Several script entries can belong to the same authored scene. Keep every entry
// navigable while giving the scene a single place in the shared catalogue.
export function passageSections(passages, byId) {
  const sections=new Map();
  for(const part of passages) {
    const n=part.first, sectionId=n.section_id || n.id;
    const key=n.day.key+'/'+sectionId;
    if(!sections.has(key)) {
      sections.set(key,{scene:byId.get(sectionId)||n, parts:[]});
    }
    part.section=sections.get(key);
    part.section.parts.push(part);
  }
  return [...sections.values()];
}
