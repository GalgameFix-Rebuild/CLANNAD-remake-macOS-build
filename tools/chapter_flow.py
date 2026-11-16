"""Conservative integer-variable liveness for compact path exploration.

Only the memoization key is reduced. Concrete routes keep every original flag,
and each choice remains an actual branch. Call returns include every matching
caller continuation, so values needed after a subroutine are never discarded.
"""
from collections import deque
import bisect

def live_variables(steps):
    def reads(value):
        if 'sum' in value:return set().union(*(reads(v) for v in value['sum']))
        return {value['variable']} if 'variable' in value else set()
    variables=set()
    for s in steps:
        if s['kind'] in ['assign','choice']:variables.add(s['variable'])
        if s['kind']=='choice':variables.update(o['level_variable'] for o in s['options'] if o.get('level_variable'))
        for key in ['value','left','right']:
            if isinstance(s.get(key),dict):variables.update(reads(s[key]))
    variables.update(['@智代コンボヒット数','@智代コンボ高さ現在','@智代コンボ高さ限界',
                      '@智代コンボチェーン数','@智代コンボ最高ヒット数'])
    bits={v:1<<i for i,v in enumerate(sorted(variables))}
    targets=sorted({s['target'] for s in steps if s['kind']=='call' and 'target' in s})
    returns={t:[] for t in targets}
    for i,s in enumerate(steps):
        if s['kind']=='call' and 'target' in s:returns[s['target']].append(i+1)
    count=len(steps);successors=[];uses=[];kills=[]
    for i,s in enumerate(steps):
        k=s['kind'];succ=[i+1] if i+1<count else []
        if k=='goto':succ=[s['target']] if s['target']<count else []
        elif k=='branch':succ += [s['false_target']] if s['false_target']<count else []
        elif k=='call' and 'target' in s:succ=[s['target']]
        elif k=='return' and s['source']['file']!='seen3415.ss':
            pos=bisect.bisect_right(targets,i)-1
            succ=returns[targets[pos]] if pos>=0 else succ
        use=kill=0
        for field in ['value','left','right']:
            v=s.get(field)
            if isinstance(v,dict):
                for variable in reads(v):use |= bits[variable]
        if k in ['assign','choice']:kill=bits[s['variable']]
        if k=='choice':
            for option in s['options']:
                if option.get('level_variable'):use |= bits[option['level_variable']]
        if k=='combo':
            for v in variables:
                if v.startswith('@智代コンボ'):use |= bits[v]
        successors.append(succ);uses.append(use);kills.append(kill)
    predecessors=[[] for _ in steps]
    for i,rows in enumerate(successors):
        for target in rows:predecessors[target].append(i)
    live=[0]*count;work=deque(range(count-1,-1,-1));queued=set(work)
    while work:
        i=work.popleft();queued.remove(i);out=0
        for target in successors[i]:out|=live[target]
        value=uses[i] | (out & ~kills[i])
        if value!=live[i]:
            live[i]=value
            for p in predecessors[i]:
                if p not in queued:work.append(p);queued.add(p)
    return bits,live
