"""Compile one bounded After Story day, retaining prior exports and real profiles."""
import copy,hashlib,json,sys
from pathlib import Path
from collections import Counter
from export_timeline import BASE

def load(path):return json.loads(path.read_text())
def build_chapter(compiler,spec):
 epoch=spec['epoch'];previous=spec['previous_epoch'];key=spec['chapter_key'];title=spec['title'];ranges=spec['ranges']
 base_score=BASE/f'assets/direction/opening-{previous}-complete-v5.json';base_story=BASE/f'assets/story/opening-{previous}-complete-v5.json';base_links=BASE/f'assets/direction/{previous}-message-links.json';profiles_path=BASE/spec['profiles']
 inputs=[base_score,base_story,base_links,profiles_path,Path(__file__),BASE/f'tools/{epoch}.py',*[BASE/'tools'/name for name in ['compile_chapters.py','chapter_commands.py','chapter_explore.py','chapter_dates.py','chapter-explorer/src/main.rs']],BASE/'reference/original/scripts/source/_CL_forCLANNAD.ss',BASE/'reference/original/scripts/source/_CL_sys01.inc']
 inputs += [BASE/f'reference/original/scripts/source/{scene}.ss' for scene in ranges]+[BASE/f'reference/original/scripts/dialogue-zh/{scene}.json' for scene in ranges]+sorted((BASE/'reference/original/localization').glob('text*.csv'))
 if spec.get('conditional_fixtures'):inputs.append(BASE/spec['conditional_fixtures'])
 inputs += [BASE/p for p in spec.get('extra_inputs',[])]
 h=hashlib.sha256()
 for p in inputs:h.update(p.read_bytes())
 cache=BASE/f'artifacts/{epoch}'/f'compiled-{h.hexdigest()}.json';cache.parent.mkdir(exist_ok=True)
 if cache.exists():
  r=load(cache);return r['story'],r['score'],{tuple(row) for row in r['message_links']}
 story,score=load(base_story),load(base_score);old_end=len(score['steps']);old_count=len(story['nodes']);entry=score['entry_points']['after-story']['cursor']
 compiler.story,compiler.score=story,score;compiler.nodes,compiler.steps=story['nodes'],score['steps'];compiler.coverage=copy.deepcopy(score['coverage']['active_source_lines']);compiler.reuse_message_ids=True;compiler.known_message_nodes={n['id']:n for n in story['nodes']};compiler.inline_message_tails=True;compiler.effect_only_combo_voices=True;compiler.bounded_next_scenes=set(spec.get('bounded_next_scenes',[]))|set(spec.get('existing_scene_entries',{}));compiler.resumable_pcm={'HOWACHA'}|set(spec.get('resumable_pcm',[]));compiler.chapter_key=key
 source=sys.modules[type(compiler).__module__]
 for scene in ranges:
  if scene not in source.SCENES:source.SCENES.append(scene)
 for scene,(first,last) in ranges.items():
  compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']};compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None;compiler.filter_mode,compiler.pending_filter='none',None
  compiler.emit('chapter',scene,first,date=title,chapter_key=key,review_day=0);compiler.compile(scene,first=first,last=last)
  continuation=scene==spec.get('continuation_scene',next(iter(ranges)))
  compiler.ends.append(compiler.emit('goto',scene,last,target=0,next_scene=spec['next_jump'] if continuation else scene+':bounded-callee-end'))
  # Source jumps to the next day's label share one resumable production exit.
  for label in spec.get('boundary_labels',{}).get(scene,[]):
   compiler.labels[(scene,label)]=len(score['steps'])-1
 for step,label in compiler.fixups:step['target']=compiler.labels[label]
 for step,scene,label in compiler.calls:step['target']=compiler.labels[(scene,f'#Z{label:02d}')]
 for step in compiler.ends:step['target']=len(score['steps'])
 # A newly imported replay branch can jump into an already compiled scene.
 # Reuse its exact source opening,including its authored setup effects.
 existing_entries={}
 for scene,line in spec.get('existing_scene_entries',{}).items():
  matches=[pc for pc,step in enumerate(score['steps'][:old_end])if step['kind']=='chapter'and step['source']==dict(file=scene+'.ss',line=line)]
  assert len(matches)==1,(scene,line,matches)
  jumps=[step for step in score['steps'][old_end:]if step['kind']=='goto'and step.get('next_scene')==scene]
  assert jumps,(scene,'No new original jump to link')
  for step in jumps:step['target']=matches[0]
  existing_entries[scene]=matches[0]
 resumed=0;resume_at=None
 for pc,step in enumerate(score['steps'][:old_end]):
  for field in ['target','false_target']:
   if step.get(field)==old_end:
    active=step.get('next_scene')==spec['previous_jump'];step[field]=old_end if active else len(score['steps']);resumed+=int(active)
    if active:resume_at=pc
 assert resumed==1
 relative=copy.deepcopy(score['steps'][entry:])
 for step in relative:
  for field in ['target','false_target']:
   if field in step:assert step[field]>=entry;step[field]-=entry
 from chapter_explore import explore_native
 profiles=load(profiles_path);fixtures=[dict(p['flags'],**{'@タイトル＿モード':2}) for p in profiles]
 # Predicate-only review fixtures stay separate from recovered normal profiles.
 # They cover source branches requiring future progress without granting it.
 conditional=[]
 if spec.get('conditional_fixtures'):
  conditional=load(BASE/spec['conditional_fixtures'])['fixtures']
  for case in conditional:
   assert case['synthetic'] and not case['normal_progress_granted']
   origin=load(BASE/case['base_profile_file'])[case['base_profile_index']]['flags']
   fixtures.append(dict(origin,**case['overrides'],**{'@タイトル＿モード':2}))
 # An optional callee can sit between several old last messages and the
 # shared production exit. Observe from the earliest boundary message so
 # memoization preserves each identity across those earlier source joins.
 boundaries=spec.get('previous_boundaries',[spec['previous_boundary']])
 observe_from=min([resume_at]+[pc for pc,step in enumerate(score['steps'][:old_end])if step.get('node_id')in boundaries])
 result=explore_native(relative,fixtures,observe_from=observe_from-entry,conditional=False)
 new=story['nodes'][old_count:];ids={n['id'] for n in new};assert len(new)==spec['message_count']
 # A preceding chapter can store its called stories after its main exit.
 # Observing that exit also sees those old callees; retain their immutable
 # routes/menus and append only this chapter's newly compiled definitions.
 prior_observed=set(result['routes'])-ids
 assert ids<=result['routes'].keys();assert prior_observed<={n['id'] for n in story['nodes'][:old_count]}
 for n in new:
  id=n['id'];state=result['states'][id];n.update(background=state['background'],portraits=state['portraits'],music_resource=state['music']);n['alternatives']=sorted(result['edges'].get(id,()));n['next']=next(iter(n['alternatives']),None);score['review_routes'][id]=dict(result['routes'][id],start_cursor=entry,chapter_key=key)
  if id in result['choices_at']:
   n['choices']=[dict(text=o['text'],target=sorted(result['choice_targets'][(id,ident)])[0]) for ident,o in result['choices_at'][id].items()];n['next']=None
 for ident in boundaries:
  previous_node=next(n for n in story['nodes'] if n['id']==ident);previous_node['alternatives']=sorted(result['edges'][ident]);previous_node['next']=previous_node['alternatives'][0]
 assert not result['dated_routes']
 from export_timeline import choice_id
 menu_options={(owner,option) for owner,option,_ in result['menu_links']}
 assert all((owner,option) in result['choice_targets'] or (owner,option) in menu_options for owner,options in result['choices_at'].items() for option in options), 'Choice has no observed continuation'
 score.setdefault('menu_entries',[]).extend(dict(owner=owner,menu_id=choice_id(relative[pc]),source=relative[pc]['source']) for owner,pc in sorted(result['menu_entries']) if pc+entry>=old_end)
 score.setdefault('menu_links',[]).extend(dict(owner=owner,option_id=option,next_menu_id=choice_id(relative[pc]),next_source=relative[pc]['source']) for owner,option,pc in sorted(result['menu_links']) if pc+entry>=old_end)
 score['terminal_messages']=sorted((set(score['terminal_messages'])-set(boundaries))|result['terminal_messages']);assert spec['last_message'] in score['terminal_messages']
 conditions=spec.get('finished_conditions',{})
 score['compatible_revisions'].append(dict(fingerprint=spec['previous_fingerprint'],identity_through=old_end,finished_cursors={ident:old_end for ident in boundaries if ident not in conditions},**(dict(conditional_finished_cursors={ident:dict(cursor=old_end,**condition)for ident,condition in conditions.items()})if conditions else {})));score['chapter_sections'][key]=dict(title=title,review_group=37,order=spec['order'],calendar=spec['calendar'],first_message=spec['first_message'])
 if spec['calendar'] is None:score['chapter_sections'][key].pop('calendar',None)
 score['coverage'][epoch+'_incremental']={k:result[k] for k in ['explored_states','executed_events','completed','maximum_choices']};score['coverage'].update(message_count=len(story['nodes']),event_count=len(score['steps']),by_kind=dict(Counter(s['kind'] for s in score['steps'])),active_source_lines=compiler.coverage)
 if prior_observed:score['coverage'][epoch+'_incremental'].update(new_message_nodes=len(ids),observed_prior_callee_messages=len(prior_observed),prior_routes_and_menus_reused=True)
 if conditional:
  score['coverage'][epoch+'_incremental'].update(genuine_profiles=len(profiles),synthetic_predicate_fixtures=len(conditional),conditional_fixture_source=spec['conditional_fixtures'])
 if existing_entries:score['coverage'][epoch+'_incremental']['existing_source_scene_entries_reused']=existing_entries
 score['scope']=spec['scope'];story.update(title='学园篇与 After Story',scope=score['scope']);score['review_routes']=dict(sorted(score['review_routes'].items()));links={tuple(row) for row in load(base_links)}|result['message_links']
 sources={row['file'] for row in score['sources']}
 score['sources'] += [dict(file=scene+'.ss',sha256=hashlib.sha256((BASE/f'reference/original/scripts/source/{scene}.ss').read_bytes()).hexdigest()) for scene in ranges if scene+'.ss' not in sources]
 r=dict(story=story,score=score,message_links=sorted(links,key=lambda r:(r[0],r[1],r[2] or -1)));cache.write_text(json.dumps(r,ensure_ascii=False)+'\n');return story,score,links
