"""Recover only the new graduation attendance profiles through actual school choices."""
import sys,json
from pathlib import Path
sys.path.insert(0,'tools')
from compile_chapters import condition,evaluate
from chapter_combo import apply
from chapter_witness import replay_choices
from after_story_profiles import permanent_names
import argparse,hashlib,os
BASE=Path(__file__).resolve().parents[1];os.chdir(BASE)
parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--write',action='store_true');args=parser.parse_args()
s=json.load(open('assets/direction/opening-school-routes-complete-v5.json'));end='chapter31.nagisa.18149930';route=s['review_routes'][end];_,em,_=replay_choices(s,route);target='chapter15.nagisa.18074010';_,tm,_=replay_choices(s,s['review_routes'][target]);baseline=json.load(open('assets/direction/after34-review-profiles.json'))[0]['flags'];rows=[]
_,ym,_=replay_choices(s,s['review_routes']['yoshino.14004600']);ym={i:v for i,v in ym.items()if s['steps'][i]['source']['file']=='seen7100.ss'}
for name,mei in [('tomoyo-no-misae',1),('tomoyo-no-misae-yoshino',1)]:
 menus={**em,**tm};menus[71273]=mei
 if name.endswith('yoshino'):menus.update(ym)
 flags={**route['initial_flags'],**baseline};pc=0;stack=[];last=None;choices=[];trace=[];seen=[]
 for _ in range(len(s['steps'])*2):
  if pc>=len(s['steps']):break
  i=pc;st=s['steps'][pc];pc+=1;k=st['kind']
  if k=='branch'and not condition(st,flags):pc=st['false_target']
  elif k=='goto':pc=st['target']
  elif k=='assign':flags[st['variable']]=evaluate(st['value'],flags)
  elif k=='combo':apply(flags,st['action'])
  elif k=='call'and'target'in st:stack.append(pc);pc=st['target']
  elif k=='return'and stack:pc=stack.pop()
  elif k=='message':last=st['node_id'];seen.append(last)
  elif k=='choice':
   opts=st['options'];fallback=next((j for j,o in enumerate(opts)if o.get('text_id')==4013310),None)
   if fallback is None:fallback=next((j for j,o in enumerate(opts)if o.get('level_variable')and flags.get(o['level_variable'],0)<2),None)
   if fallback is None:fallback=int(opts[0]['text']=='重来')
   option=menus.get(i,fallback)
   if st['source']['file']in['seen1008.ss','seen1009.ss']:option=len(opts)-1
   if st['source']['file']=='seen6430.ss'and any(o['text']=='最后就交给我'for o in opts):option=next(j for j,o in enumerate(opts)if o['text']=='最后就交给我')
   flags[st['variable']]=option;choices.append(option);trace.append(dict(pc=i,source=st['source'],option=option,text=opts[option]['text']))
   assert len(choices)<160,trace[-12:]
 else:raise AssertionError('Did not finish')
 p={k:flags[k]for k in permanent_names()if k in flags};assert last==end;assert p.get('@光')==7;assert p.get('@子育て編クリアした',0)==0;assert p['@@バスケメンバー智代に決定']==1;assert p['@@渚シナリオで渚、智代と知り合った']==1;assert p.get('@@芽衣来訪により渚と美佐枝出会った',0)==0;assert p.get('@@バスケメンバー美佐枝に決定',0)==0;assert p.get('@@芳野のＣＤを買った',0)==int(name.endswith('yoshino'));print(name,last,'light',p['@光'],flush=True)
 rows.append(dict(case=name,initial_flags={**route['initial_flags'],**baseline},choices=choices,actual_ending=last,permanent_flags=p,authored_menu_trail=trace,school_messages=len(seen),actual_tomoyo_meeting_seen='chapter15.nagisa.18074010'in seen,actual_misae_meeting_seen='nagisa-mei.18150650'in seen))
assert len(rows)==2 and all(r['actual_tomoyo_meeting_seen']and not r['actual_misae_meeting_seen']for r in rows)
prior=json.load(open('assets/direction/after34-review-profiles.json'));assert len(prior)==9
profiles=prior+[dict(flags=r['permanent_flags'])for r in rows];assert len({json.dumps(p,sort_keys=True)for p in profiles})==11
proof=dict(scope='Only newly required graduation attendance inheritance: two actual Nagisa good-ending replays choose to let Mei go alone and recruit Tomoyo; one also follows original Yoshino help choices. No route flags are assigned outside source execution. Existing school-completion proof and nine prior profiles are reused; no older media or full-school test sweep.',school_score='assets/direction/opening-school-routes-complete-v5.json',school_score_sha256=hashlib.sha256(Path('assets/direction/opening-school-routes-complete-v5.json').read_bytes()).hexdigest(),base_profiles='assets/direction/after34-review-profiles.json',base_profile_index=0,prior_profiles_unchanged=True,recorded_prefix_route=target,synthetic=False,normal_progress_granted=False,additional_profiles=rows)
for name,data in [('assets/direction/after44-review-profiles.json',profiles),('assets/direction/after44-profile-witnesses.json',proof)]:
 p=Path(name)
 if args.write:p.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
 else:assert json.loads(p.read_text())==data,name
print('AFTER44_GENUINE_PROFILES',len(profiles))
