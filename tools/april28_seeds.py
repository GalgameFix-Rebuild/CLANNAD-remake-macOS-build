"""Recover concrete old-boundary witnesses without reviewing old content."""
import hashlib,json
from export_timeline import BASE
from chapter_dates import parse_label, parse_id


def boundary_seeds(old, steps, batch="april28"):
    from compile_chapters import condition,evaluate
    from chapter_combo import apply
    end=len(old['steps'])
    targets={i:s['target'] for i,s in enumerate(steps[:end]) if s['kind']=='goto' and old['steps'][i].get('target')==end and end<=s['target']<len(steps)}
    key=hashlib.sha256(json.dumps([targets,old['review_routes']],sort_keys=True).encode()).hexdigest()
    cache=BASE/f'artifacts/{batch}/entry-seeds-{key}.json'
    cache.parent.mkdir(parents=True,exist_ok=True)
    if cache.exists():return json.loads(cache.read_text())
    routes={(tuple(sorted(r['initial_flags'].items())),tuple(r['choices'])) for r in old['review_routes'].values()}
    fixtures=[];seeds=[];seen=set()
    for initial,choices in sorted(routes):
        flags=dict(initial);selected=[];choice_iter=iter(choices);pc=0;stack=[];previous=None
        bg='KURO';prepared=None;portraits=[];music='BGM26A';day=14;visited_menus=set()
        for _ in range(end*2):
            if pc>=end:break
            index=pc;s=old['steps'][pc];pc+=1;k=s['kind']
            if k=='branch':
                if not condition(s,flags):pc=s['false_target']
            elif k=='goto':
                pc=s['target']
                if index in targets:
                    seed=dict(flags=flags.copy(),selected=selected.copy(),pc=targets[index],previous=previous,
                              bg=bg,prepared=prepared,portraits=portraits,music=music,day=day,stack=stack.copy())
                    signature=json.dumps(seed,sort_keys=True)
                    if signature not in seen:seeds.append(seed);fixtures.append(dict(initial));seen.add(signature)
            elif k=='assign':flags[s['variable']]=evaluate(s['value'],flags)
            elif k=='combo':apply(flags,s['action'])
            elif k=='call' and 'target' in s:stack.append(pc);pc=s['target']
            elif k=='return' and stack:pc=stack.pop()
            elif k=='chapter':day=parse_label(s['date'])
            elif k=='calendar_start':day=parse_id(s['id'])
            elif k=='prepare_scene':prepared=s['resource']
            elif k=='scene':
                bg=s['resource'] if s['resource']!='CURRENT' else prepared or bg
                if s.get('update_background'):prepared=bg
                portraits=s.get('portraits',[])
            elif k=='music':music=s['resource']
            elif k=='botan':portraits=[s['resource']]
            elif k=='message':previous=s['node_id']
            elif k=='choice':
                signature=(index,tuple(sorted(flags.items())),tuple(stack),min(len(selected),len(choices)))
                if signature in visited_menus:break # A partial witness can exhaust every mastered prank option.
                visited_menus.add(signature)
                options=s['options']
                fallback=next((i for i,o in enumerate(options) if o.get('text_id')==4013310),None)
                if fallback is None:fallback=next((i for i,o in enumerate(options) if o.get('level_variable') and flags.get(o['level_variable'],0)<2),None)
                if fallback is None:fallback=int(options[0]['text']=='重来')
                chosen=next(choice_iter,fallback);selected.append(chosen);flags[s['variable']]=chosen
        else:raise AssertionError('Cached boundary witness failed to terminate')
    assert set(targets.values()) <= {s["pc"] for s in seeds}, "Missing concrete boundary witness"
    data=dict(fixtures=fixtures,seeds=seeds)
    cache.write_text(json.dumps(data,ensure_ascii=False)+'\n');return data


def merge_observations(result,extra):
    for field in ['routes','states']:
        for key,value in extra[field].items():result[field].setdefault(key,value)
    for key,value in extra['dated_routes'].items():result['dated_routes'].setdefault(key,value)
    for key,route in extra['routes'].items():
        if route['day']!=result['routes'][key]['day']:result['dated_routes'].setdefault(f"{route['day']}:{key}",route)
    for field in ['edges','choice_targets']:
        for key,values in extra[field].items():result[field].setdefault(key,set()).update(values)
    for key,value in extra['choices_at'].items():result['choices_at'].setdefault(key,{}).update(value)
    for field in ['message_links','menu_links','menu_entries','terminal_messages']:result[field].update(extra[field])
    for field in ['completed','executed_events','explored_states']:result[field]+=extra[field]
    result['maximum_choices']=max(result['maximum_choices'],extra['maximum_choices'])
    return result
