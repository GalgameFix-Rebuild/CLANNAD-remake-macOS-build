"""Recover three additional genuine Nagisa ending profiles for Yoshino dialogue.

Only authored choices change: decline/help the worker, search for a third player,
and ask for the last shot. Repeated search choices retain their original order.
No local route flags are synthesized.
"""
from pathlib import Path
import sys,json
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply
from chapter_witness import replay_choices
from after_story_profiles import permanent_names
A=Path('artifacts/after11');A.mkdir(exist_ok=True);s=json.load(open('assets/direction/opening-school-routes-complete-v5.json'));end=s['review_routes']['chapter31.nagisa.18149930'];_,em,_=replay_choices(s,end);prefixes={}
for name,node in [('met','yoshino.14004600'),('basketball','chapter17.nagisa.18088190')]:
 _,menus,_=replay_choices(s,s['review_routes'][node]);prefixes[name]={i:c for i,c in menus.items() if s['steps'][i]['source']['file'] in (['seen7100.ss'] if name=='met' else ['seen6428.ss','seen6430.ss'])}
def menu_sequences(route):
 flags=dict(route['initial_flags']);pc=0;stack=[];inputs=iter(route['choices']);out={}
 for _ in range(len(s['steps'])*2):
  if pc>=len(s['steps']):return out
  i=pc;t=s['steps'][pc];pc+=1;k=t['kind']
  if k=='branch':
   if not condition(t,flags):pc=t['false_target']
  elif k=='goto':pc=t['target']
  elif k=='assign':flags[t['variable']]=evaluate(t['value'],flags)
  elif k=='combo':apply(flags,t['action'])
  elif k=='call' and 'target' in t:stack.append(pc);pc=t['target']
  elif k=='return' and stack:pc=stack.pop()
  elif k=='choice':
   c=next(inputs,None)
   if c is None:return out
   out.setdefault(i,[]).append(c);flags[t['variable']]=c
 raise AssertionError('Recorded choices did not stop')
ball_sequences={i:cs for i,cs in menu_sequences(s['review_routes']['chapter17.nagisa.18088190']).items() if s['steps'][i]['source']['file'] in ['seen6428.ss','seen6430.ss']}
base=json.load(open('assets/direction/after02-review-profiles.json'))[0]
results=[]
for case in [('left',),('met',),('basketball','met')]:
 menus=em.copy()
 for name in case:
  if name!='basketball':menus.update(prefixes['met' if name=='left' else name])
 if 'left' in case:menus[31978]=1 # Original second choice: decline to help.
 queues={i:cs.copy() for i,cs in ball_sequences.items()} if 'basketball' in case else {}
 if 'basketball' in case:menus[100038]=1 # Original final-shot choice: give the last shot to Tomoya.
 # Persistent game values override source defaults, including the saved round.
 flags={**end['initial_flags'],**base['flags']};pc=0;stack=[];last=None;choices=[];messages=[];trace=[]
 for _ in range(len(s['steps'])*2):
  if pc>=len(s['steps']):break
  i=pc;t=s['steps'][pc];pc+=1;k=t['kind']
  if k=='branch':
   if not condition(t,flags):pc=t['false_target']
  elif k=='goto':pc=t['target']
  elif k=='assign':flags[t['variable']]=evaluate(t['value'],flags)
  elif k=='combo':apply(flags,t['action'])
  elif k=='call' and 'target' in t:stack.append(pc);pc=t['target']
  elif k=='return' and stack:pc=stack.pop()
  elif k=='message':last=t['node_id'];messages.append(last)
  elif k=='choice':
   opts=t['options'];fallback=next((j for j,o in enumerate(opts) if o.get('text_id')==4013310),None)
   if fallback is None:fallback=next((j for j,o in enumerate(opts) if o.get('level_variable') and flags.get(o['level_variable'],0)<2),None)
   if fallback is None:fallback=int(opts[0]['text']=='重来')
   c=queues[i].pop(0) if queues.get(i) else menus.get(i,fallback)
   if t['source']['file'] in ['seen1008.ss','seen1009.ss']:c=len(opts)-1
   choices.append(c);flags[t['variable']]=c;trace.append((i,t['source'],c,[o['text'] for o in opts],last));
   if len(choices)>=160:raise AssertionError(trace[-12:])
 else:raise AssertionError('Did not terminate')
 profile={k:flags[k] for k in permanent_names() if k in flags}
 row=dict(case=case,actual_ending=last,choices=choices,flags=profile,yoshino_met=flags.get('@@芳野に学生編で出会った'),yoshino_basketball=flags.get('@@バスケメンバー芳野に決定'),left_without_help=flags.get('@@芳野と会ったが手伝わずに去った'),actual_school_meeting_seen='yoshino.14004600' in messages,actual_basketball_seen='chapter17.nagisa.18088190' in messages)
 results.append(row);print({k:v for k,v in row.items() if k not in ['choices','flags']},flush=True)
A.joinpath('candidate-profile-witnesses.json').write_text(json.dumps(results,ensure_ascii=False,indent=2)+'\n')

expected=[(0,0,1),(1,0,0),(1,1,0)]
for row,values in zip(results,expected):
 assert row['actual_ending']=='chapter31.nagisa.18149930'
 assert (row['yoshino_met'],row['yoshino_basketball'],row['left_without_help'])==values
profiles=json.load(open('assets/direction/after02-review-profiles.json'))
assert len(profiles)==4
for row in results:profiles.append({'flags':row['flags']})
assert len({json.dumps(p,sort_keys=True) for p in profiles})==7
Path('assets/direction/after11-review-profiles.json').write_text(json.dumps(profiles,ensure_ascii=False,indent=2)+'\n')
proof=dict(base_profiles='assets/direction/after02-review-profiles.json',base_profile_index=0,school_score='assets/direction/opening-school-routes-complete-v5.json',school_initial_flags=end['initial_flags'],additional_profiles=results)
Path('assets/direction/after11-profile-witnesses.json').write_text(json.dumps(proof,ensure_ascii=False,indent=2)+'\n')
print('AFTER11_GENUINE_PROFILES',len(profiles),flush=True)
