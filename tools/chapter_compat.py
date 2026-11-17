"""Find the logical continuation of each formerly bounded terminal path."""

def finished_continuations(old, steps, groups, current_terminals):
    from compile_chapters import condition, evaluate
    from chapter_combo import apply
    result={}
    for ident in old.get('terminal_messages', []):
        if ident in current_terminals:continue
        route=old['review_routes'][ident]
        flags=route['initial_flags'].copy();choices=iter(route['choices'])
        pc=0;stack=[];boundary=None
        for _ in range(len(old['steps'])*2):
            if pc==len(old['steps']):break
            index=pc;s=old['steps'][pc];pc+=1;k=s['kind']
            if k=='branch':
                if not condition(s,flags):pc=s['false_target']
            elif k=='assign':flags[s['variable']]=evaluate(s['value'],flags)
            elif k=='combo':apply(flags,s['action'])
            elif k=='choice':flags[s['variable']]=next(choices)
            elif k=='call' and 'target' in s:stack.append(pc);pc=s['target']
            elif k=='return' and stack:pc=stack.pop()
            elif k=='goto':
                pc=s['target']
                if pc==len(old['steps']):boundary=index
        else:raise AssertionError(('Legacy path failed to finish',ident))
        if boundary is None:continue # Older prefix revisions use finished_cursor.
        source=old['steps'][boundary]['source']
        for index in groups[(source['file'],source['line'])]:
            step=steps[index]
            if step['kind']=='chapter':result[ident]=index+1;break
            if step['kind']=='goto' and step['target']<len(steps):result[ident]=step['target']
    return result
