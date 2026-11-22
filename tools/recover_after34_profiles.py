"""Replay only two existing Nagisa ending witnesses for a newly needed inheritance edge."""
from pathlib import Path
import json,sys,hashlib,argparse,os
BASE=Path(__file__).resolve().parents[1];os.chdir(BASE)
parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--write',action='store_true',help='Regenerate the two witnessed profiles; default validates existing records.');args=parser.parse_args()
from compile_chapters import condition,evaluate
from chapter_combo import apply
from after_story_profiles import permanent_names
A=Path('artifacts/after34');score_path=Path('assets/direction/opening-school-routes-complete-v5.json');s=json.load(score_path.open());existing=json.load(open('assets/direction/after11-review-profiles.json'));base=existing[0]['flags'];end='chapter31.nagisa.18149930'
a=json.load(open('assets/direction/after02-profile-witnesses.json'))[0];b=next(r for r in json.load(open('assets/direction/after11-profile-witnesses.json'))['additional_profiles'] if r['case']==['met']);source_cases=[('sanae-false-cd0',a['choices'],0),('sanae-false-cd1',b['choices'],1)]
proof=[];new=[]
for name,recorded,cd in source_cases:
 flags={**s['review_routes'][end]['initial_flags'],**base};pc=0;stack=[];last=None;inputs=iter(recorded);choices=[];changed=[]
 for _ in range(len(s['steps'])*2):
  if pc>=len(s['steps']):break
  index=pc;t=s['steps'][pc];pc+=1;k=t['kind']
  if k=='branch':
   if not condition(t,flags):pc=t['false_target']
  elif k=='goto':pc=t['target']
  elif k=='assign':flags[t['variable']]=evaluate(t['value'],flags)
  elif k=='combo':apply(flags,t['action'])
  elif k=='call' and 'target' in t:stack.append(pc);pc=t['target']
  elif k=='return' and stack:pc=stack.pop()
  elif k=='message':last=t['node_id']
  elif k=='choice':
   selected=next(inputs)
   if t['source']['file']=='seen6502.ss' and [o.get('text_id') for o in t['options']]==[18120510,18120520]:
    changed.append(dict(pc=index,source=t['source'],previous=selected,selected=1,text_id=18120520,text=t['options'][1]['text']));selected=1
   flags[t['variable']]=selected;choices.append(selected)
 else:raise AssertionError('Witness did not terminate')
 assert next(inputs,None) is None;assert last==end,(name,last);assert len(changed)==1;profile={k:flags[k] for k in permanent_names() if k in flags};assert profile.get('@@早苗さんを好きだと開き直った',0)==0;assert profile.get('@@芳野のＣＤを買った',0)==cd;assert profile['@光']==7
 required=['@'+n+'シナリオをクリアした' for n in ['渚','風子','智代','杏','ことみ','有紀寧','春原・芽衣','椋・勝平','美佐枝','幸村']]+['@有紀寧の光ゲットした','@美佐枝の光ゲットした'];assert all(profile.get(k)==1 for k in required)
 new.append(dict(flags=profile));proof.append(dict(case=name,actual_ending=last,choices=choices,changed_choice=changed[0],permanent_flags=profile,normal_after_story_unlock_kept=True));print(name,last,changed[0],flush=True)
def keep(path,value):
 p=Path(path)
 if args.write:p.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
 else:assert json.loads(p.read_text())==value,path
keep('assets/direction/after34-review-profiles.json',existing+new)
keep('assets/direction/after34-profile-witnesses.json',dict(scope='Only the newly affected Sanae inheritance interface: two recorded Nagisa good-ending witnesses replayed with the original alternative answer. Existing completed-school permanent proof reused; no historical media or full-school sweep.',school_score=str(score_path),school_score_sha256=hashlib.sha256(score_path.read_bytes()).hexdigest(),base_profiles='assets/direction/after11-review-profiles.json',base_profile_index=0,existing_profiles_unchanged=True,additional_profiles=proof))
print('AFTER34_GENUINE_PROFILES',len(existing+new))
