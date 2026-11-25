"""Recover a completed-school permanent profile through recorded real choices."""
import re,json
from compile_chapters import BASE,condition,evaluate
from chapter_combo import apply
from chapter_witness import replay_choices

def permanent_names():
 text=(BASE/'reference/original/scripts/source/_CL_sys01.inc').read_text()
 return sorted(m[1].replace('＠','@') for m in re.finditer(r'#DEFINE\s+([＠@]\S+)\s+G\[(\d+)\]',text) if int(m[2])<64)

def completed_profile(score, proof_path=None):
 names=permanent_names();profile={};proof=[]
 def replay(target,stop=False):
  route=score['review_routes'][target];_,menus,_=replay_choices(score,route)
  # The review route supplies input decisions. Start a normal new game with
  # only the permanent flags earned on previous runs.
  flags=profile.copy();pc=0;stack=[];selected=[];previous=None
  for _ in range(len(score['steps'])*2):
   if pc>=len(score['steps']):break
   i=pc;s=score['steps'][pc];pc+=1;k=s['kind']
   if k=='branch':
    if not condition(s,flags):pc=s['false_target']
   elif k=='goto':pc=s['target']
   elif k=='assign':flags[s['variable']]=evaluate(s['value'],flags)
   elif k=='combo':apply(flags,s['action'])
   elif k=='call' and 'target' in s:stack.append(pc);pc=s['target']
   elif k=='return' and stack:pc=stack.pop()
   elif k=='message':
    previous=s['node_id']
    if stop and previous==target:break
   elif k=='choice':
    options=s['options'];fallback=next((j for j,o in enumerate(options) if o.get('text_id')==4013310),None)
    if fallback is None:fallback=next((j for j,o in enumerate(options) if o.get('level_variable') and flags.get(o['level_variable'],0)<2),None)
    choice=menus.get(i,fallback if fallback is not None else int(options[0]['text']=='重来'))
    if s['source']['file'] in ['seen1008.ss','seen1009.ss']:choice=len(options)-1
    flags[s['variable']]=choice;selected.append(choice);assert len(selected)<160
  else:raise AssertionError(('Profile replay did not terminate',target))
  assert not stop or previous==target,(target,previous)
  profile.update({k:flags[k] for k in names if k in flags})
  proof.append(dict(requested_witness=target,actual_ending=previous,choices=selected,permanent_flags=profile.copy()))
 for id in ['misae.10027710','chapter31.tomoyo.05090490','chapter31.ryou.02120220','kotomi-epilogue.03115110','chapter17.yukine.08054380','mei.07054750','kappei.11032260','yukimura-ending.09002590','chapter35.fuko.04110320','chapter31.nagisa.18149930']:
  replay(id)
 for flag in ['@美佐枝の光ゲットした','@有紀寧の光ゲットした']:
  if profile.get(flag)==1:continue
  index=next(i for i,s in enumerate(score['steps']) if s['kind']=='assign' and s['variable']==flag and s['value']=={'literal':1})
  target=next(s['node_id'] for s in score['steps'][index:] if s['kind']=='message');replay(target)
 required=['@'+name+'シナリオをクリアした' for name in ['渚','風子','智代','杏','ことみ','有紀寧','春原・芽衣','椋・勝平','美佐枝','幸村']]+['@有紀寧の光ゲットした','@美佐枝の光ゲットした']
 assert all(profile.get(k)==1 for k in required),{k:profile.get(k) for k in required}
 baseline=profile.copy()
 index=next(i for i,s in enumerate(score['steps']) if s['kind']=='assign' and s['variable']=='@ヒトデは親父にあげた' and s['value']=={'literal':1})
 target=next(s['node_id'] for s in score['steps'][index:] if s['kind']=='message');replay(target,stop=True)
 assert profile.get('@ヒトデは親父にあげた')==1
 profiles=[baseline,profile.copy()]
 path=proof_path if proof_path is not None else BASE/'artifacts/after01/profile-witnesses.json'
 path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json.dumps(proof,ensure_ascii=False,indent=2)+'\n')
 return profiles
