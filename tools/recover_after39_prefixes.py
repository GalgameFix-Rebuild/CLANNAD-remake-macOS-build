"""Recover authored prefix choices already witnessed by the bounded explorer."""
from pathlib import Path
import json,sys
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply as combo
A=Path('artifacts/after39')
if(A/'result.json').exists():result=json.load(open(A/'result.json'))
else:
 from compile_chapters import Compiler
 from after39 import build_chapter
 story,score,links=build_chapter(Compiler());result=dict(story=story,score=score)
score=result['score'];steps=score['steps'];old_end=181829;profiles=json.load(open('assets/direction/after34-review-profiles.json'));genuine=[dict(p['flags'],**{'@タイトル＿モード':2})for p in profiles];new=result['story']['nodes'][91393:];targets={n['id']for n in new};witnesses={};cache={}
tracked=['@同棲編・親父に会わなかった','@同棲編・親父に会ったけど途中で帰った']
for id in sorted(targets):
 route=score['review_routes'][id];initial=route['initial_flags'];assert initial in genuine;key=(genuine.index(initial),tuple(route['choices']))
 if key in cache:prefix,flags=cache[key]
 else:
  flags=initial.copy();pc=route['start_cursor'];stack=[];chosen=0
  for _ in range(50000):
   if pc>=old_end:break
   st=steps[pc];pc+=1;k=st['kind']
   if k=='branch':
    if not condition(st,flags):pc=st['false_target']
   elif k=='goto':pc=st['target']
   elif k=='assign':flags[st['variable']]=evaluate(st['value'],flags)
   elif k=='choice':flags[st['variable']]=route['choices'][chosen];chosen+=1
   elif k=='call'and'target'in st:stack.append(pc);pc=st['target']
   elif k=='return'and stack:pc=stack.pop()
   elif k=='combo':combo(flags,st['action'])
  else:raise AssertionError('Missing proposal entry')
  assert pc==old_end and not stack,(id,pc,stack);prefix=route['choices'][:chosen];cache[key]=(prefix,flags.copy())
 ident=(key[0],tuple(prefix))
 row=witnesses.setdefault(ident,dict(profile_index=key[0],choices=prefix,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),witness_messages=[]));row['witness_messages'].append(id)
# The two father-related bad conditions share all new messages, so bounded
# reachability needs only one of them. Recover the second through its actual
# old menus as well, without assigning either inherited predicate by hand.
initial=genuine[0];flags=initial.copy();pc=score['entry_points']['after-story']['cursor'];stack=[];prefix=[];owner=None
for _ in range(50000):
 if pc>=old_end:break
 st=steps[pc];pc+=1;k=st['kind']
 if k=='message':owner=st['node_id']
 elif k=='branch':
  if not condition(st,flags):pc=st['false_target']
 elif k=='goto':pc=st['target']
 elif k=='assign':flags[st['variable']]=evaluate(st['value'],flags)
 elif k=='choice':
  option=1 if owner=='after-story.19040820'else 0
  flags[st['variable']]=option;prefix.append(option)
 elif k=='call'and'target'in st:stack.append(pc);pc=st['target']
 elif k=='return'and stack:pc=stack.pop()
 elif k=='combo':combo(flags,st['action'])
else:raise AssertionError('Missing original abandoned-visit prefix')
assert pc==old_end and not stack;assert tuple(flags.get(v,0)for v in tracked)==(0,1)
witnesses.setdefault((0,tuple(prefix)),dict(profile_index=0,choices=prefix,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),witness_messages=[],recovery='Original father menu19040820=visit,19043950=leave; all other preceding menus choose their first authored option.'))
rows=list(witnesses.values());assert set().union(*(set(r['witness_messages'])for r in rows))==targets;assert {tuple(r['inherited_flags'].values())for r in rows}=={(0,0),(0,1),(1,0)}
out=dict(scope='Real authored prefix choices for new source conditions; nine previously recovered school profiles reused, no synthetic overrides or player progress granted.',base_profiles='assets/direction/after34-review-profiles.json',independent_start='after-story',previous_events=old_end,new_messages=248,synthetic=False,normal_progress_granted=False,witnesses=rows)
Path('assets/direction/after39-prefix-witnesses.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print('AFTER39_PREFIX_WITNESSES',len(rows),{tuple(r['inherited_flags'].values())for r in rows})
