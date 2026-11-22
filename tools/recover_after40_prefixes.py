"""Replay actual father-visit menu choices for each genuine After Story profile."""
from pathlib import Path
import json,sys
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply as combo
A=Path('artifacts/after40')
if(A/'result.json').exists():result=json.load(open(A/'result.json'))
else:
 from compile_chapters import Compiler
 from after40 import build_chapter
 story,score,links=build_chapter(Compiler());result=dict(story=story,score=score)
score=result['score'];steps=score['steps'];old_end=182237;profiles=json.load(open('assets/direction/after34-review-profiles.json'));tracked=['@同棲編・親父に会わなかった','@同棲編・親父に会ったけど途中で帰った'];witnesses=[]
for index,profile in enumerate(profiles):
 flags=dict(profile['flags'],**{'@タイトル＿モード':2});pc=score['entry_points']['after-story']['cursor'];stack=[];choices=[];owner=None;menus=[]
 for _ in range(50000):
  if pc>=old_end:break
  st=steps[pc];pc+=1;k=st['kind']
  if k=='message':owner=st['node_id']
  elif k=='branch':
   if not condition(st,flags):pc=st['false_target']
  elif k=='goto':pc=st['target']
  elif k=='assign':flags[st['variable']]=evaluate(st['value'],flags)
  elif k=='choice':
   option=1 if owner in['after-story.19040820','after-story.19043950']else 0
   flags[st['variable']]=option;choices.append(option);menus.append(dict(owner=owner,option=option))
  elif k=='call'and'target'in st:stack.append(pc);pc=st['target']
  elif k=='return'and stack:pc=stack.pop()
  elif k=='combo':combo(flags,st['action'])
 else:raise AssertionError('Missing Akio trial entry')
 assert pc==old_end and not stack;assert all(flags.get(v,0)==0 for v in tracked);assert flags.get('@子育て編クリアした',0)==0
 assert dict((r['owner'],r['option'])for r in menus)['after-story.19040820']==1;assert dict((r['owner'],r['option'])for r in menus)['after-story.19043950']==1
 witnesses.append(dict(profile_index=index,choices=choices,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),entry_message='after-story.19057530',authored_menu_trail=menus))
assert len(witnesses)==9
out=dict(scope='Each genuine profile takes the two actual father menus: visit, then complete the visit. All other earlier choices take their first authored option. Both bad predicates stay false through source execution; no flags manually overridden and no future progress granted.',base_profiles='assets/direction/after34-review-profiles.json',independent_start='after-story',previous_events=old_end,new_messages=349,synthetic=False,normal_progress_granted=False,witnesses=witnesses)
Path('assets/direction/after40-prefix-witnesses.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print('AFTER40_REAL_PREFIXES',len(witnesses),sorted({r['light']for r in witnesses}))
