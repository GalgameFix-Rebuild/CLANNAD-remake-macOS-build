"""Replay genuine After Story prefixes for all graduation attendance variants."""
from pathlib import Path
import json,sys
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply as combo
BASE=Path(__file__).resolve().parents[1];A=BASE/'artifacts/after44';r=json.load(open(A/'result.json'));score=r['score'];steps=score['steps'];old_end=183846;profiles=json.load(open(BASE/'assets/direction/after44-review-profiles.json'));genuine=[dict(p['flags'],**{'@タイトル＿モード':2})for p in profiles];targets={n['id']for n in r['story']['nodes'][92468:]};tracked=['@渚シナリオで渚、智代と知り合った','@バスケメンバー智代に決定','@芽衣来訪により渚と美佐枝出会った','@バスケメンバー美佐枝に決定','@２９日渚シナリオで公子さんと出会った','@芳野シナリオで伊吹先生に会った'];witnesses={};cache={}
def replay(index,recorded=None,suffix=None):
 flags=genuine[index].copy();pc=score['entry_points']['after-story']['cursor'];stack=[];chosen=[];owner=None;trail=[]
 for _ in range(60000):
  if pc>=old_end:break
  i=pc;st=steps[pc];pc+=1;k=st['kind']
  if k=='message':owner=st['node_id']
  elif k=='branch':
   if not condition(st,flags):pc=st['false_target']
  elif k=='goto':pc=st['target']
  elif k=='assign':flags[st['variable']]=evaluate(st['value'],flags)
  elif k=='choice':
   if recorded is not None:option=recorded[len(chosen)]
   else:option=1 if owner in['after-story.19040820','after-story.19043950']else suffix[0]if owner=='after-story.19062140'else suffix[1]if owner=='after-story.19063420'else 0
   flags[st['variable']]=option;chosen.append(option);trail.append(dict(owner=owner,source=st['source'],option=option,text=st['options'][option]['text']))
  elif k=='call'and'target'in st:stack.append(pc);pc=st['target']
  elif k=='return'and stack:pc=stack.pop()
  elif k=='combo':combo(flags,st['action'])
 else:raise AssertionError('Graduation entry not reached')
 assert pc==old_end and not stack;assert flags.get('@子育て編クリアした',0)==0;assert flags.get('@同棲編・親父に会わなかった',0)==0;assert flags.get('@同棲編・親父に会ったけど途中で帰った',0)==0
 if recorded is not None:assert chosen==recorded
 return chosen,flags,trail
for index in range(11):
 for suffix in [[0],[1,0],[1,1]]:
  chosen,flags,trail=replay(index,suffix=suffix);ident=(index,tuple(chosen));witnesses[ident]=dict(profile_index=index,choices=chosen,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),authored_menu_trail=trail,source='eleven genuine school profiles through all three actual New Year menu paths',witness_messages=[])
assert len(witnesses)==33
for id in sorted(targets):
 route=score['review_routes'][id];assert route['initial_flags']in genuine;index=genuine.index(route['initial_flags']);key=(index,tuple(route['choices']))
 if key not in cache:cache[key]=replay(index,recorded=route['choices'])
 chosen,flags,trail=cache[key];ident=(index,tuple(chosen));row=witnesses.setdefault(ident,dict(profile_index=index,choices=chosen,inherited_flags={v:flags.get(v,0)for v in tracked},light=flags.get('@光',0),authored_menu_trail=trail,source='existing bounded explorer authored route replayed to the new chapter entry',witness_messages=[]));row['witness_messages'].append(id)
rows=list(witnesses.values());assert set().union(*(set(w['witness_messages'])for w in rows))==targets
attendance={(bool(w['inherited_flags'][tracked[2]]or w['inherited_flags'][tracked[3]]),bool(w['inherited_flags'][tracked[4]]or w['inherited_flags'][tracked[5]]))for w in rows};assert attendance=={(False,False),(False,True),(True,False),(True,True)}
assert {bool(w['inherited_flags'][tracked[0]]and w['inherited_flags'][tracked[1]])for w in rows}=={False,True}
out=dict(scope='Eleven genuine recovered school profiles and actual prior menus; all three New Year paths plus the additional authored prefixes needed for four graduation attendance combinations. No route flags overridden or future progress granted.',base_profiles='assets/direction/after44-review-profiles.json',school_witnesses='assets/direction/after44-profile-witnesses.json',independent_start='after-story',previous_events=old_end,new_messages=402,synthetic=False,normal_progress_granted=False,baseline_prefixes=33,witnesses=rows)
Path('assets/direction/after44-prefix-witnesses.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');print('AFTER44_AUTHORED_PREFIXES',len(rows),'ATTENDANCE',attendance,'LIGHT',sorted({w['light']for w in rows}))
