"""Exact chapter exploration: native batch tool plus a Python reference VM."""
import hashlib
import json
import os
import struct
from pathlib import Path
import subprocess
from chapter_flow import ConditionalLiveness, solve
from chapter_dates import parse_label, parse_id

BASE=Path(__file__).resolve().parents[1]
TOOL=BASE/'tools/chapter-explorer/Cargo.toml'
TARGET=BASE/'.build-deps/chapter-explorer-target'

def engine_fingerprint():
    digest=hashlib.sha256()
    for path in sorted([TOOL,TOOL.with_name('Cargo.lock'),*(TOOL.parent/'src').rglob('*.rs')]):
        digest.update(str(path.relative_to(BASE)).encode());digest.update(path.read_bytes())
    return digest.hexdigest()


def retain_native_result(input_path,output_path,engine):
    # Called only after a successful traversal. Keep an exact-input result
    # when later edits affect localization exclusions or navigation only.
    json.loads(output_path.read_text())
    metadata=dict(engine_sha256=engine,request_sha256=hashlib.sha256(input_path.read_bytes()).hexdigest(),
                  output_sha256=hashlib.sha256(output_path.read_bytes()).hexdigest())
    output_path.with_suffix('.meta.json').write_text(json.dumps(metadata)+'\n')


def explore_python(steps,fixtures,conditional=False):
    from compile_chapters import condition,evaluate
    routes, edges, states, choices_at, choice_targets = {}, {}, {}, {}, {}
    route_days, dated_routes = {}, {}
    message_links = set();menu_links=set();menu_entries=set()
    from chapter_flow import ConditionalLiveness
    liveness=ConditionalLiveness(steps,condition,selectors=[] if not conditional else None)
    bits,live=liveness.bits,liveness.base
    # The PC already identifies the live variable names. Store just their
    # values, with the VM's implicit-zero semantics, rather than repeating
    # Japanese names in millions of memoization entries.
    live_names={mask:tuple(v for v,bit in sorted(bits.items()) if bit&mask) for mask in set(live)}
    from chapter_combo import apply as apply_combo
    visited=set();completed=0;max_choices=0;executed=0
    terminal_messages=set()
    # Lossless numeric encoding of the same memoization tuple. Keeping
    # nested Python tuples for millions of states needlessly retains
    # separate flag, portrait and call-stack allocations for each PC.
    memo_symbols={};memo_structs={}
    wide_variables={s['variable'] for s in steps if s['kind']=='assign' and
                    (set(s['value'])!={'literal'} or not 0<=s['value']['literal']<=255)}
    wide_variables.update(v for v in bits if v.startswith('@智代コンボ'))
    wide_variables.update(v for f in fixtures for v,n in f.items() if not 0<=n<=255)
    flag_formats={mask:''.join('i' if v in wide_variables else 'B' for v in names)
                  for mask,names in live_names.items()}
    def symbol(value):
        if value not in memo_symbols:memo_symbols[value]=len(memo_symbols)
        return memo_symbols[value]
    def memo_key(pc,flags,previous,bg,prepared,portraits,music,pending_choice,stack,day):
        mask=liveness.mask(pc,flags)
        if mask not in live_names:
            live_names[mask]=tuple(v for v,bit in sorted(bits.items()) if bit&mask)
            flag_formats[mask]=''.join('i' if v in wide_variables else 'B' for v in live_names[mask])
        fields=[pc,symbol(mask),symbol(previous),symbol(bg),symbol(prepared),symbol(music),symbol(pending_choice),
                day,len(portraits),len(stack),*(symbol(p) for p in portraits),*stack,
                *(flags.get(v,0) for v in live_names[mask])]
        format_key=(mask,len(portraits),len(stack))
        encoder=memo_structs.get(format_key)
        if encoder is None:
            encoder=struct.Struct('<'+'I'*(10+len(portraits)+len(stack))+flag_formats[mask])
            memo_structs[format_key]=encoder
        return encoder.pack(*fields)
    for initial_flags in fixtures:
        work=[dict(flags=initial_flags.copy(),pc=0,previous=None,selected=[],bg='KURO',prepared=None,portraits=[],music='BGM26A',pending_choice=None,stack=[],day=14)]
        while work:
            state=work.pop()
            flags,pc,previous,selected,bg,prepared,portraits,music,pending_choice,stack,day=(state[k] for k in ['flags','pc','previous','selected','bg','prepared','portraits','music','pending_choice','stack','day'])
            for _ in range(len(steps)*2):
                if pc>=len(steps):
                    completed+=1
                    if previous:terminal_messages.add(previous)
                    break
                if steps[pc]['kind'] in ['branch','goto','choice','call','return']:
                    key=memo_key(pc,flags,previous,bg,prepared,portraits,music,pending_choice,stack,day)
                    if key in visited:break
                    visited.add(key)
                    if len(visited)%1000000==0:print(f'Explored {len(visited):,} states; {executed:,} events; {len(routes):,} messages',flush=True)
                executed+=1
                step=steps[pc];pc+=1;k=step['kind']
                if k=='branch':
                    if not condition(step,flags):pc=step['false_target']
                elif k=='goto':pc=step['target']
                elif k=='assign':flags[step['variable']]=evaluate(step['value'],flags)
                elif k=='chapter':day=step['review_day'] if 'review_day' in step else parse_label(step['date'])
                elif k=='calendar_start':day=step['review_day'] if 'review_day' in step else parse_id(step['id'])
                elif k=='combo':apply_combo(flags,step['action'])
                elif k=='call' and 'target' in step:stack.append(pc);pc=step['target']
                elif k=='return' and stack:pc=stack.pop()
                elif k=='prepare_scene':prepared=step['resource']
                elif k=='scene':
                    bg=step['resource'] if step['resource']!='CURRENT' else prepared or bg
                    if step.get('update_background'):prepared=bg
                    portraits=step.get('portraits',[])
                elif k=='music':music=step['resource']
                elif k=='botan':portraits=[step['resource']]
                elif k=='choice':
                    if pending_choice:menu_links.add((*pending_choice,pc-1))
                    else:menu_entries.add((previous,pc-1))
                    choices_at.setdefault(previous,{})
                    choices_at[previous].update({o['text_id']:o for o in step['options']})
                    for chosen in reversed(range(len(step['options']))):
                        f=flags.copy();f[step['variable']]=chosen
                        work.append(dict(flags=f,pc=pc,previous=previous,selected=selected+[chosen],bg=bg,prepared=prepared,portraits=portraits.copy(),music=music,pending_choice=(previous,step['options'][chosen]['text_id']),stack=stack.copy(),day=day))
                    max_choices=max(max_choices,len(selected)+1)
                    break
                elif k=='message':
                    id=step['node_id']
                    routes.setdefault(id,dict(initial_flags=initial_flags.copy(),choices=selected.copy(),day=day))
                    route_days.setdefault(id,day)
                    if day!=route_days[id]:
                        dated_routes.setdefault(f'{day}:{id}',dict(initial_flags=initial_flags.copy(),choices=selected.copy(),day=day))
                    states.setdefault(id,dict(background=bg,portraits=portraits.copy(),music=music))
                    if previous:
                        option_id = pending_choice[1] if pending_choice else None
                        message_links.add((previous,id,option_id))
                    if pending_choice:
                        choice_targets.setdefault(pending_choice,set()).add(id);pending_choice=None
                    if previous:edges.setdefault(previous,set()).add(id)
                    previous=id
            else:raise AssertionError('Unexpected source loop')
    return dict(routes=routes,edges=edges,states=states,choices_at=choices_at,
                choice_targets=choice_targets,dated_routes=dated_routes,message_links=message_links,
                menu_links=menu_links,menu_entries=menu_entries,terminal_messages=terminal_messages,completed=completed,maximum_choices=max_choices,
                executed_events=executed,explored_states=len(visited),conditional_liveness_tables=len(liveness.tables))


_FLOW_CACHE={}

def flow_data(steps,observe_from=0):
    """Precompute the reference VM's immutable-selector masks for native use.

    Boolean cases accelerate the authored route flags. Any other observed
    integer falls back to conservative base liveness in the native VM.
    """
    name=hashlib.sha256(json.dumps([observe_from,steps],ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
    if name in _FLOW_CACHE:return _FLOW_CACHE[name]
    from compile_chapters import condition
    flow=ConditionalLiveness(steps,condition)
    if observe_from:
        from chapter_flow import project_prefix
        flow.successors,flow.uses,flow.kills,rounds=project_prefix(steps,flow.bits,flow.successors,flow.uses,flow.kills,observe_from)
        flow.base=solve(flow.successors,flow.uses,flow.kills)
        print(f'Projected prior display-only dependencies in {rounds} rounds',flush=True)
    bits,live=flow.bits,flow.base
    names=sorted(bits,key=bits.get)
    variables={v:i for i,v in enumerate(names)}
    masks=sorted(set(live));indices={m:i for i,m in enumerate(masks)}
    live_sets=[[variables[v] for v,b in bits.items() if b&m] for m in masks]
    def mask_id(mask):
        if mask not in indices:
            indices[mask]=len(live_sets)
            live_sets.append([variables[v] for v,b in bits.items() if b&mask])
        return indices[mask]
    pcs={}
    for pc,s in enumerate(steps):
        if s['kind'] in ['branch','goto','choice','call','return'] and flow.frozen[pc]:
            pcs.setdefault(flow.frozen[pc],[]).append(pc)
    conditional=[None]*len(steps);groups=[];cases=[];case_slots=[]
    for frozen,positions in sorted(pcs.items()):
        selectors=flow.names[frozen];group=len(groups)
        groups.append([variables[v] for v in selectors])
        for pc in positions:conditional[pc]=dict(group=group,cases=[0]*(1<<len(selectors)))
        relevant=[(pc,s) for pc,s in enumerate(steps) if s['kind']=='branch' and not (flow.uses[pc]&~frozen)]
        for case in range(1<<len(selectors)):
            known={v:(case>>i)&1 for i,v in enumerate(selectors)}
            cases.append(dict(positions=positions,branches=[(pc,pc+1 if condition(s,known) else s['false_target']) for pc,s in relevant]))
            case_slots.append((case,positions))
    folder=BASE/'artifacts/chapter-explorer';folder.mkdir(parents=True,exist_ok=True)
    spec=dict(successors=flow.successors,uses=[[i for i,v in enumerate(names) if flow.bits[v]&mask] for mask in flow.uses],
              kills=[[i for i,v in enumerate(names) if flow.bits[v]&mask] for mask in flow.kills],words=(len(names)+63)//64,cases=cases)
    raw=json.dumps(spec,separators=(',',':')).encode();key=hashlib.sha256(raw+(TOOL.parent/'src/bin/flow.rs').read_bytes()).hexdigest()
    inp=folder/f'flow-{key}-input.json';out=folder/f'flow-{key}-output.json'
    if not out.is_file():
        inp.write_bytes(raw);native_binary()
        subprocess.run([str(TARGET/'release/flow'),str(inp),str(out)],check=True,cwd=BASE)
    for (case,positions),masks_for_case in zip(case_slots,json.loads(out.read_text()),strict=True):
        for pc,hex_mask in zip(positions,masks_for_case,strict=True):conditional[pc]['cases'][case]=mask_id(int(hex_mask,16))
    data=dict(variables=names,live=[indices[m] for m in live],live_sets=live_sets,
              conditional_groups=groups,conditional_live=conditional)
    _FLOW_CACHE.clear();_FLOW_CACHE[name]=data
    return data


def request_data(steps,fixtures,conditional=True,observe_from=0):
    if conditional:
        data=flow_data(steps,observe_from=observe_from)
    else:
        from chapter_flow import live_variables
        bits,live=live_variables(steps)
        names=sorted(bits,key=bits.get)
        masks=sorted(set(live));indices={mask:i for i,mask in enumerate(masks)}
        data=dict(variables=names,live=[indices[m] for m in live],
                  live_sets=[[i for i,name in enumerate(names) if bits[name]&mask] for mask in masks])
    names=data['variables'].copy();variables={v:i for i,v in enumerate(names)}
    for f in fixtures:
        for v in f:
            if v not in variables:variables[v]=len(names);names.append(v)
    wide={s['variable'] for s in steps if s['kind']=='assign' and
          (set(s['value'])!={'literal'} or not 0<=s['value']['literal']<=255)}
    wide.update(v for v in names if v.startswith('@智代コンボ'))
    wide.update(v for f in fixtures for v,n in f.items() if not 0<=n<=255)
    return dict(data,steps=steps,fixtures=fixtures,variables=names,wide=[v in wide for v in names])


def native_binary():
    subprocess.run(['cargo','build','--release','--offline','--locked','--manifest-path',str(TOOL),
                    '--target-dir',str(TARGET)],check=True,cwd=BASE)
    return TARGET/'release/clannad-chapter-explorer'


def explore_native(steps,fixtures,observe_from=0,seeds=None,conditional=None):
    request=request_data(steps,fixtures,conditional=(seeds is None) if conditional is None else conditional,observe_from=observe_from)
    if observe_from:request['observe_from']=observe_from
    if seeds is not None:request['seeds']=seeds
    raw=json.dumps(request,ensure_ascii=False,separators=(',',':')).encode()
    folder=BASE/'artifacts/chapter-explorer';folder.mkdir(parents=True,exist_ok=True)
    name=hashlib.sha256(raw).hexdigest();input_path=folder/(name+'-input.json');output_path=folder/(name+'-output.json')
    input_path.write_bytes(raw)
    engine=engine_fingerprint();metadata_path=output_path.with_suffix('.meta.json')
    cached=False
    if output_path.is_file() and metadata_path.is_file():
        metadata=json.loads(metadata_path.read_text())
        cached=metadata.get('engine_sha256')==engine and metadata.get('request_sha256')==name and metadata.get('output_sha256')==hashlib.sha256(output_path.read_bytes()).hexdigest()
    if not cached:
        subprocess.run([str(native_binary()),str(input_path),str(output_path)],check=True,cwd=BASE)
        retain_native_result(input_path,output_path,engine)
    result=json.loads(output_path.read_text())
    result['edges']={k:set(v) for k,v in result['edges'].items()}
    order={}
    for s in steps:
        for option in s.get('options',[]):order.setdefault(option['text_id'],len(order))
    result['choices_at']={k:{int(i):o for i,o in sorted(v.items(),key=lambda row:order[int(row[0])])} for k,v in result['choices_at']}
    result['choice_targets']={(owner,option):set(targets) for owner,option,targets in result['choice_targets']}
    result['message_links']={tuple(row) for row in result['message_links']}
    result['menu_links']={tuple(row) for row in result['menu_links']}
    result['menu_entries']={tuple(row) for row in result['menu_entries']}
    result['terminal_messages']=set(result['terminal_messages'])
    return result


def explore(steps,fixtures):
    backend=explore_python if os.environ.get('CLANNAD_CHAPTER_EXPLORER')=='python' else explore_native
    # Keep completed fixture batches reusable when a new persistent profile
    # flag is added. Each batch is exhaustively explored; union their observed
    # edges and retain the earliest real witness for each message/date.
    # A longer date suffix can keep more earlier flags live. Bound the number
    # of initial profiles sharing one visited table, then union every complete
    # result. This limits memory without dropping any fixture or path.
    batch_size=4
    results=[backend(steps,fixtures[i:i+batch_size]) for i in range(0,len(fixtures),batch_size)]
    result=results[0]
    for extra in results[1:]:
        for ident,route in extra['routes'].items():
            if ident in result['routes'] and route['day']!=result['routes'][ident]['day']:
                result['dated_routes'].setdefault(f"{route['day']}:{ident}",route)
            result['routes'].setdefault(ident,route)
        for key,route in extra['dated_routes'].items():result['dated_routes'].setdefault(key,route)
        for key,state in extra['states'].items():result['states'].setdefault(key,state)
        for field in ['edges','choice_targets']:
            for key,values in extra[field].items():result[field].setdefault(key,set()).update(values)
        for key,options in extra['choices_at'].items():result['choices_at'].setdefault(key,{}).update(options)
        for field in ['message_links','menu_links','menu_entries','terminal_messages']:result[field].update(extra[field])
        for field in ['completed','executed_events','explored_states','conditional_liveness_tables']:result[field]+=extra[field]
        result['maximum_choices']=max(result['maximum_choices'],extra['maximum_choices'])
    result['dated_routes']={key:route for key,route in result['dated_routes'].items() if route['day']!=result['routes'][key.split(':',1)[1]]['day']}
    # Native hash-map serialization order must not change the shipped score's
    # byte fingerprint (and invalidate saves) after an identical fresh audit.
    for field in ['routes','dated_routes','states']:
        result[field]=dict(sorted(result[field].items()))
    result['batches']=len(results)
    return result
