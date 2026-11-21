"""Rebuild saved Nagisa/Tomoyo variants using genuine original choices."""
import sys,json
from pathlib import Path
from compile_chapters import condition,evaluate
from chapter_combo import apply
from after_story_profiles import permanent_names
from chapter_witness import replay_choices
from export_timeline import BASE
import os
os.chdir(BASE)
s=json.load(open('assets/direction/opening-school-routes-complete-v5.json'));variant=s['review_routes']['chapter9.nagisa.18033270'];end=s['review_routes']['chapter31.nagisa.18149930'];_,vm,_=replay_choices(s,variant);_,em,_=replay_choices(s,end);candidate=dict(end_route=end,variant_menus=vm,end_menus=em);names=permanent_names();base=json.load(open('assets/direction/after01-review-profiles.json'));menus={int(k):v for k,v in candidate['end_menus'].items()};menus.update({int(k):v for k,v in candidate['variant_menus'].items()});profiles=base.copy();proof=[]
for profile in base:
 flags={**candidate['end_route']['initial_flags'],**profile['flags']};pc=0;stack=[];choices=[];last=None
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
  elif k=='message':last=t['node_id']
  elif k=='choice':
   opts=t['options'];fallback=next((j for j,o in enumerate(opts) if o.get('text_id')==4013310),None)
   if fallback is None:fallback=next((j for j,o in enumerate(opts) if o.get('level_variable') and flags.get(o['level_variable'],0)<2),None)
   if fallback is None:fallback=int(opts[0]['text']=='重来')
   c=menus.get(i,fallback)
   if t['source']['file'] in ['seen1008.ss','seen1009.ss']:c=len(opts)-1
   choices.append(c);flags[t['variable']]=c
 else:raise AssertionError('variant failed to end')
 print('RESULT',last,'Tomoyo met',flags.get('@渚シナリオで渚、智代と知り合った'),'Saved',flags.get('@@渚シナリオで渚、智代と知り合った'),'donated',flags.get('@ヒトデは親父にあげた'),flush=True)
 assert last=='chapter31.nagisa.18149930';assert flags.get('@@渚シナリオで渚、智代と知り合った')==1
 p=dict(flags={k:flags[k] for k in names if k in flags});profiles.append(p);proof.append(dict(previous_profile=profile,school_witness='chapter9.nagisa.18033270',ending_witness=last,choices=choices,permanent_flags=p['flags']))
Path('assets/direction/after02-review-profiles.json').write_text(json.dumps(profiles,ensure_ascii=False,indent=2)+'\n');Path('assets/direction/after02-profile-witnesses.json').write_text(json.dumps(proof,ensure_ascii=False,indent=2)+'\n')
