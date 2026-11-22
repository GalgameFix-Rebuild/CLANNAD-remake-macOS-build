"""Recover authored prefix choices already witnessed by the bounded explorer."""
from pathlib import Path
import json,sys
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply as combo
A=Path('artifacts/after37')
if(A/'result.json').exists():result=json.load(open(A/'result.json'))
else:
 from compile_chapters import Compiler
 from after37 import build_chapter
 story,score,links=build_chapter(Compiler());result=dict(story=story,score=score)
score=result['score'];steps=score['steps'];old_end=180746;profiles=json.load(open('assets/direction/after34-review-profiles.json'));genuine=[dict(p['flags'],**{'@タイトル＿モード':2})for p in profiles];new=result['story']['nodes'][90838:];targets={n['id']for n in new};witnesses={};cache={}
tracked=['@同棲編・パンツ取ろうとした','@同棲編・タンスを漁った','@同棲編・渚にエッチなことさせようとした']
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
  else:raise AssertionError('Missing summer family entry')
  assert pc==old_end and not stack,(id,pc,stack);prefix=route['choices'][:chosen];cache[key]=(prefix,flags.copy())
 ident=(key[0],tuple(prefix))
 row=witnesses.setdefault(ident,dict(profile_index=key[0],choices=prefix,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),witness_messages=[]));row['witness_messages'].append(id)
rows=list(witnesses.values());assert set().union(*(set(r['witness_messages'])for r in rows))==targets;assert any(all(r['inherited_flags'].values())for r in rows);assert any(not all(r['inherited_flags'].values())for r in rows)
out=dict(scope='Real authored prefix choices for new source conditions; nine previously recovered school profiles reused, no synthetic overrides or player progress granted.',base_profiles='assets/direction/after34-review-profiles.json',independent_start='after-story',previous_events=old_end,new_messages=387,synthetic=False,normal_progress_granted=False,witnesses=rows)
Path('assets/direction/after37-prefix-witnesses.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print('AFTER37_PREFIX_WITNESSES',len(rows),{tuple(r['inherited_flags'].values())for r in rows})
