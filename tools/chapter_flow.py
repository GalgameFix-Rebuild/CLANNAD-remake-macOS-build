"""Conservative integer-variable liveness for compact path exploration.

Only the memoization key is reduced. Concrete routes keep every original flag,
and each choice remains an actual branch. Call returns include every matching
caller continuation, so values needed after a subroutine are never discarded.
"""
from collections import deque
import bisect

def flow_inputs(steps):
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
    return bits,successors,uses,kills


def solve(successors,uses,kills):
    count=len(successors)
    predecessors=[[] for _ in successors]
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
    return live


def live_variables(steps):
    bits,successors,uses,kills=flow_inputs(steps)
    return bits,solve(successors,uses,kills)


class ConditionalLiveness:
    """Specialize only on selectors which cannot be assigned again.

    The future-write union includes both branch arms and all possible call
    returns. A selector outside this union is immutable for the whole suffix.
    Its observed value can therefore safely eliminate impossible CFG edges.
    Branch reads are retained, and callers encode the resulting mask in their
    memo key. This is lossless; it does not sample or cap concrete paths.
    """
    SELECTORS=(
        '@１６日演劇部を手伝う約束をした','@１５日放課後、渚と会った',
        '@２０日ことみルート確定','@２２日智代シナリオ離脱しなかった',
        '@風子と知り合った','@２１日渚の涙パン食べた',
        '@１８日朋也がバスケ部だったことを知る','@秋生早苗に会った',
    )
    def __init__(self,steps,condition,selectors=None):
        self.steps,self.condition=steps,condition
        self.bits,self.successors,self.uses,self.kills=flow_inputs(steps)
        self.base=solve(self.successors,self.uses,self.kills)
        definitions=[self.kills[i] | (self.uses[i] if s['kind']=='combo' else 0)
                     for i,s in enumerate(steps)]
        writes=solve(self.successors,definitions,[0]*len(steps))
        self.selectors=tuple(v for v in (selectors if selectors is not None else self.SELECTORS) if v in self.bits)
        selector_mask=sum(self.bits[v] for v in self.selectors)
        self.frozen=[selector_mask & ~mask for mask in writes]
        self.names={mask:tuple(v for v in self.selectors if mask & self.bits[v]) for mask in set(self.frozen)}
        self.tables={}

    def mask(self,pc,flags):
        frozen=self.frozen[pc]
        if not frozen:return self.base[pc]
        names=self.names[frozen]
        values=tuple(flags.get(v,0) for v in names)
        key=(frozen,values)
        if key not in self.tables:
            known=dict(zip(names,values,strict=True));successors=list(self.successors)
            for i,s in enumerate(self.steps):
                if s['kind']=='branch' and not (self.uses[i] & ~frozen):
                    target=i+1 if self.condition(s,known) else s['false_target']
                    successors[i]=[target] if target<len(self.steps) else []
            self.tables[key]=solve(successors,self.uses,self.kills)
        return self.tables[key][pc]


def project_prefix(steps, bits, successors, uses, kills, observe_from):
    """Drop only prefix conditions whose arms have the same next flag effect.

    Prior dialogue, stage and audio observations are outside this analysis.
    Calls/returns and cyclic control flow remain barriers. The native VM still
    executes the original instructions, retaining a concrete witness; only
    flags proven irrelevant to all later observed branches leave its memo key.
    """
    successors=[list(row) for row in successors];uses=uses.copy();kills=kills.copy()
    from chapter_combo import HITS,HEIGHT,LIMIT
    chain='@智代コンボチェーン数';best='@智代コンボ最高ヒット数'
    def mask(names):return sum(bits[v] for v in names)
    combo_effects={}
    for pc,s in enumerate(steps):
        if s['kind']!='combo':continue
        action=s['action'];effects={}
        if action in ['start','start_solo']:effects={v:0 for v in [HITS,HEIGHT,LIMIT,chain]}
        elif action in ['weak','medium','special_a','special_b','special_b_silent']:
            effects={HITS:mask([HITS]),HEIGHT:mask([HEIGHT,LIMIT])}
        elif action=='raise_limit':effects={LIMIT:mask([LIMIT])}
        elif action=='chain':effects={chain:mask([chain])}
        elif action=='close_counter':effects={best:mask([best,HITS])}
        combo_effects[pc]=effects
        uses[pc]=0
        for deps in effects.values():uses[pc]|=deps
        kills[pc]=mask(effects)
    rounds=0
    while True:
        live=solve(successors,uses,kills);changed=False
        for pc,s in enumerate(steps[:observe_from]):
            if s['kind']=='assign' and not any(live[t]&kills[pc] for t in successors[pc]):
                if uses[pc] or kills[pc]:uses[pc]=kills[pc]=0;changed=True
        for pc,effects in combo_effects.items():
            out=0
            for t in successors[pc]:out|=live[t]
            active_effects={v:deps for v,deps in effects.items() if out&bits[v]}
            use=0
            for deps in active_effects.values():use|=deps
            kill=mask(active_effects)
            if use!=uses[pc] or kill!=kills[pc]:uses[pc]=use;kills[pc]=kill;changed=True
        memo={};active=set()
        def next_effect(start):
            # Iterative DFS avoids recursion through thousands of dialogue lines.
            pending=[(start,False)]
            while pending:
                pc,finish=pending.pop()
                if pc in memo:continue
                if pc>=observe_from or pc>=len(steps):memo[pc]=pc;continue
                if finish:
                    active.discard(pc)
                    targets={memo.get(t,t) for t in successors[pc]}
                    memo[pc]=next(iter(targets)) if len(targets)==1 else pc
                    continue
                if pc in active:
                    memo[pc]=pc;continue
                s=steps[pc]
                if s['kind'] in ['call','return'] or kills[pc]:
                    memo[pc]=pc;continue
                active.add(pc);pending.append((pc,True))
                for t in successors[pc]:
                    if t not in memo:pending.append((t,False))
            return memo[start]
        for pc,s in enumerate(steps[:observe_from]):
            if s['kind']=='branch' and uses[pc] and len(successors[pc])==2:
                if next_effect(successors[pc][0])==next_effect(successors[pc][1]):
                    uses[pc]=0;successors[pc]=successors[pc][:1];changed=True
        rounds+=1
        if not changed:return successors,uses,kills,rounds
