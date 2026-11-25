"""Restore the three original Kappei-bad lines in both retained common-ending copies.

One shared source body is called from the existing true branch, preserving every
old event index and each copy's own return address. No date/chapter is invented.
"""
from pathlib import Path
import copy,json,hashlib
from collections import Counter
from export_timeline import BASE
KEY='school-ending-completion';PREVIOUS_FINGERPRINT='4cfb9547a5b7d3fd';OLD_END=199881
IDS=[f'school-ending.{i:08d}'for i in range(90780,90810,10)]

def trace(score,route,wanted,menu_choices=None,collect_from=()):
 from compile_chapters import condition,evaluate
 from chapter_dates import parse_label,parse_id
 from chapter_combo import apply as combo
 flags=copy.deepcopy(route['initial_flags']);pc=route.get('start_cursor',0);choices=iter(route['choices']);used=[];stack=[];previous=None;bg='KURO';prepared=None;portraits=[];music='BGM26A';day=14;found={};edges=set();actual_calls=[]
 for _ in range(1000000):
  if pc>=len(score['steps']):break
  at=pc;s=score['steps'][pc];pc+=1;k=s['kind']
  if k=='branch':
   if not condition(s,flags):pc=s['false_target']
  elif k=='goto':pc=s['target']
  elif k=='assign':flags[s['variable']]=evaluate(s['value'],flags)
  elif k=='choice':
   value=next(choices) if menu_choices is None else menu_choices.get(s['options'][0]['text_id'],0)
   assert 0<=value<len(s['options']);used.append(value);flags[s['variable']]=value
  elif k=='combo':combo(flags,s['action'])
  elif k=='chapter':day=s.get('review_day',parse_label(s['date'])if not s['date'].startswith('After Story')else 0)
  elif k=='calendar_start':day=s['review_day'] if 'review_day' in s else parse_id(s['id'])
  elif k=='call'and s.get('target')is not None:
   stack.append(pc);pc=s['target']
   if s.get('source')==dict(file='seen0444.ss',line=82):actual_calls.append(dict(cursor=at,return_cursor=at+1,flags=copy.deepcopy(flags),previous=previous))
  elif k=='return'and stack:pc=stack.pop()
  elif k=='prepare_scene':prepared=s['resource']
  elif k=='scene':
   bg=(prepared or bg)if s['resource']=='CURRENT'else s['resource'];portraits=s.get('portraits',[])
  elif k=='music':music=s['resource']
  elif k=='message':
   ident=s['node_id']
   if previous and(previous in wanted or ident in wanted or previous in collect_from):edges.add((previous,ident,None))
   if ident in wanted:found[ident]=dict(background=bg,portraits=portraits,music=music,day=day,flags=copy.deepcopy(flags),choices=used.copy(),previous=previous,return_stack=stack.copy())
   previous=ident
   if len(found)==len(wanted)and ident not in wanted:return found,edges,actual_calls
 assert len(found)==len(wanted),(list(found),len(used),previous,pc)
 return found,edges,actual_calls

def add_inherited_message_links(story, score, links):
    """Replay school choices that change the graduation guests and restaurant memories."""
    from chapter_witness import replay_choices
    from after_story_profiles import permanent_names

    witness_path = BASE / 'assets/direction/after44-profile-witnesses.json'
    witness = json.loads(witness_path.read_text())['additional_profiles'][-1]
    base_choices = {row['pc']: row['option'] for row in witness['authored_menu_trail']}
    school_options = {option['text_id']: (pc, index) for pc in base_choices
                      for index, option in enumerate(score['steps'][pc]['options'])}
    permanent = set(permanent_names())
    entry = score['entry_points']['after-story']['cursor']
    owners = {'after-story.19068530', 'after-story.19068550', 'after-story.19081460'}
    # Both reconciliation menus must continue the visit for this prefix to reach graduation.
    menu_choices = {19040840: 1, 19043970: 1}
    # Consult the teacher before the twins meet Nagisa. The two other school
    # menus independently determine Tomoyo's and Mei's graduation attendance.
    variants = [(18035730, tomoyo, mei) for tomoyo in (18031770, 18031780)
                for mei in (18062240, 18062250)]
    variants.append((49270,))  # Decline the April 23 phone call, so Mei never plans the visit.
    for choices in variants:
        school_choices = dict(base_choices)
        school_choices.update(school_options[choice] for choice in choices)
        _, _, flags = replay_choices(score, witness, overrides=school_choices)
        assert flags.get('@渚シナリオをクリアした') and flags.get('@光', 0) >= 7
        route = dict(initial_flags={k: v for k, v in flags.items() if k in permanent},
                     start_cursor=entry, choices=[])
        _, edges, _ = trace(score, route, {'after-story.19081530'}, menu_choices, owners)
        links.update(edge for edge in edges if edge[0] in owners)
    for node in story['nodes']:
        if node['id'] in owners:
            node['alternatives'] = sorted({target for source, target, _ in links if source == node['id']})

def build_chapter(compiler):
 story=json.loads((BASE/'assets/story/opening-after90-complete-v5.json').read_text());score=json.loads((BASE/'assets/direction/opening-after90-complete-v5.json').read_text());links={tuple(r)for r in json.loads((BASE/'assets/direction/after90-message-links.json').read_text())};assert len(score['steps'])==OLD_END
 compiler.nodes=story['nodes'];compiler.steps=score['steps'];compiler.rows['seen0444']={r['text_id']:r for r in json.loads((BASE/'reference/original/scripts/dialogue-zh/seen0444.json').read_text())['dialogue']};compiler.background='BG010';compiler.close=False;compiler.pending_voice=None;compiler.inline_message_tails=True
 compiler.compile('seen0444',first=83,last=85);compiler.emit('return','seen0444',85,reason='Return to the existing next instruction after each original guarded common-ending copy.')
 assert len(compiler.nodes)==101384 and len(compiler.steps)==OLD_END+4
 sites=[]
 # Preserve old terminal jumps. Appended source text must never open an old ending.
 for step in score['steps'][:OLD_END]:
  for key in ['target','false_target']:
   if step.get(key)==OLD_END:step[key]=len(score['steps'])
 for pc,s in enumerate(score['steps'][:OLD_END]):
  if s.get('source')==dict(file='seen0444.ss',line=82)and s['kind']=='goto':
   guard=score['steps'][pc-1];assert guard['kind']=='branch'and guard['left']==dict(variable='@勝平バッド')and guard['op']=='=='and guard['right']==dict(literal=1)and guard['false_target']==pc+1 and s['target']==pc+1
   s.update(kind='call',target=OLD_END,restores_original_source_lines=[83,84,85]);sites.append(pc)
 assert len(sites)==2,sites
 witness=score['review_routes']['kappei.11027070'];states,edges,calls=trace(score,witness,set(IDS));assert len(calls)==1 and calls[0]['flags'].get('@勝平バッド')==1 and calls[0]['cursor']in sites
 for n in story['nodes'][-3:]:
  state=states[n['id']];n.update(background=state['background'],portraits=state['portraits'],music_resource=state['music']);nexts=sorted(b for a,b,_ in edges if a==n['id']);assert len(nexts)==1;n.update(alternatives=nexts,next=nexts[0]);score['review_routes'][n['id']]=dict(initial_flags=witness['initial_flags'],choices=state['choices'],day=state['day'],**({'start_cursor':witness['start_cursor']}if'start_cursor'in witness else{}))
  score.setdefault('dated_review_routes',{})[str(state['day'])+':'+n['id']]=copy.deepcopy(score['review_routes'][n['id']])
 for a,b,_ in edges:
  node=next(n for n in story['nodes']if n['id']==a)
  node['alternatives']=sorted(set(node.get('alternatives',[]))|{b})
  if node.get('next')is None:node['next']=b
 links|=edges
 score['compatible_revisions'].append(dict(fingerprint=PREVIOUS_FINGERPRINT,identity_through=OLD_END,finished_cursors={}))
 score['coverage']['excluded_source_messages']=[r for r in score['coverage']['excluded_source_messages']if not(r['source']['scene']=='seen0444'and r['source']['text_id']in[90780,90790,90800])]
 score['coverage'].update(message_count=len(story['nodes']),event_count=len(score['steps']),by_kind=dict(Counter(s['kind']for s in score['steps'])))
 score['coverage'][KEY]=dict(new_messages=3,new_events=4,restored_guarded_copies=sites,new_physical_art=0,new_audio=0,unrelated_old_paths_not_reexplored=True)
 score['scope']='All prior source content plus the original three Kappei-bad common-ending lines seen0444:83–85. Existing guarded copies call one shared body and return in place;no new date/chapter/voice/art or progress. One existing genuine fresh-school witness from original choices and unchanged flags;incremental branch/snapshot checks only.';story['scope']=score['scope']
 proof=dict(base_fingerprint=PREVIOUS_FINGERPRINT,source=dict(file='seen0444.ss',lines=[83,85],sha256=hashlib.sha256((BASE/'reference/original/scripts/source/seen0444.ss').read_bytes()).hexdigest()),witness_message='kappei.11027070',witness_route=witness,states=states,executed_original_guard=calls,guarded_copies=sites,message_links=sorted(edges),synthetic_normal_flags=False)
 p=BASE/'artifacts/school-ending-completion';p.mkdir(exist_ok=True);(p/'source-witness.json').write_text(json.dumps(proof,ensure_ascii=False,indent=2)+'\n')
 return story,score,links
