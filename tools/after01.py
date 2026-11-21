"""After Story's separate entry: fantasy XI and the bakery opening before April5."""
import copy,hashlib,json,sys
from pathlib import Path
from collections import Counter
from export_timeline import BASE
from after_story_profiles import permanent_names,completed_profile

BASE_SCORE=BASE/'assets/direction/opening-school-routes-complete-v5.json'
BASE_STORY=BASE/'assets/story/opening-school-routes-complete-v5.json'
BASE_LINKS=BASE/'assets/direction/school-routes-message-links.json'
PREVIOUS_FINGERPRINT='9bfc93434e425368'
CHAPTER_KEY='after-01'
TITLE='After Story · 开篇'
REVIEW_GROUP=37
RANGES={'seen6800':(1,389),'seen6900':(1294,1378)}
NEW_SCENES=[]

def load(path):return json.loads(path.read_text())

def build_chapter(compiler):
 source=sys.modules[type(compiler).__module__]
 inputs=[BASE_SCORE,BASE_STORY,BASE_LINKS,Path(__file__),BASE/'tools/after_story_profiles.py',BASE/'tools/compile_chapters.py',BASE/'tools/chapter_commands.py',BASE/'tools/chapter_explore.py',BASE/'tools/chapter_dates.py',BASE/'tools/chapter-explorer/src/main.rs',BASE/'reference/original/scripts/source/_CL_sys01.inc',BASE/'reference/original/scripts/source/_CL_forCLANNAD.inc']
 inputs += [BASE/f'reference/original/scripts/source/{scene}.ss' for scene in RANGES]
 inputs += [BASE/'reference/original/scripts/source'/name for name in ['_system_title.ss','_system_dialog.ss','seen9035.ss']]
 inputs += [BASE/f'reference/original/scripts/dialogue-zh/{scene}.json' for scene in RANGES]
 inputs += sorted((BASE/'reference/original/localization').glob('text*.csv'))
 h=hashlib.sha256()
 for p in inputs:h.update(p.read_bytes())
 cache=BASE/'artifacts/after01'/f'compiled-{h.hexdigest()}.json';cache.parent.mkdir(exist_ok=True)
 if cache.exists():
  r=load(cache);return r['story'],r['score'],{tuple(row) for row in r['message_links']}
 story,score=load(BASE_STORY),load(BASE_SCORE);old_end=len(score['steps']);old_ids={n['id'] for n in story['nodes']}
 compiler.story,compiler.score=story,score;compiler.nodes,compiler.steps=story['nodes'],score['steps'];compiler.coverage=copy.deepcopy(score['coverage']['active_source_lines'])
 compiler.reuse_message_ids=True;compiler.known_message_nodes={n['id']:n for n in story['nodes']};compiler.inline_message_tails=True;compiler.effect_only_combo_voices=True;compiler.bounded_next_scenes=set();compiler.resumable_pcm={'HOWACHA'}
 for scene in RANGES:
  if scene not in source.SCENES:source.SCENES.append(scene)
  compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
 compiler.emit('chapter','seen6800',1,date=TITLE,chapter_key=CHAPTER_KEY,review_day=0)
 # The title controller displays the inherited-data notice before calling After Story.
 compiler.scene('_system_title',569,4,resource='SIRO',close=True)
 compiler.emit('graphic_caption','_system_dialog',336,index=11,resource='AFTER_INHERIT',x=640,y=480,duration_ms=1,replace=True)
 compiler.emit('wait','_system_dialog',83,duration_ms=3000,interruptible=False)
 compiler.emit('caption_clear','_system_dialog',84,duration_ms=0)
 compiler.emit('wait','_system_title',571,duration_ms=1000,interruptible=False)
 boundary=None
 for scene,(first,last) in RANGES.items():
  compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None;compiler.filter_mode,compiler.pending_filter='none',None
  compiler.compile(scene,first=first,last=last)
  if scene=='seen6800':boundary=compiler.emit('goto',scene,last,target=0,next_scene='seen6800:after-opening-boundary')
 for step,scene,entry in compiler.calls:step['target']=compiler.labels[(scene,f'#Z{entry:02d}')]
 for step,key in compiler.fixups:step['target']=compiler.labels[key]
 boundary['target']=len(compiler.steps)
 for step in compiler.ends:step['target']=len(compiler.steps)
 for step in compiler.steps[:old_end]:
  for key in ['target','false_target']:
   if step.get(key)==old_end:step[key]=len(compiler.steps)
 relative=copy.deepcopy(score['steps'][old_end:])
 for step in relative:
  for key in ['target','false_target']:
   if key in step:assert step[key]>=old_end;step[key]-=old_end
 profiles=completed_profile(load(BASE_SCORE));fixtures=[dict(p,**{'@タイトル＿モード':2}) for p in profiles]
 from chapter_explore import explore_native
 result=explore_native(relative,fixtures,conditional=False)
 newnodes=story['nodes'][len(old_ids):];assert {n['id'] for n in newnodes}==result['routes'].keys()
 for n in newnodes:
  id=n['id'];state=result['states'][id];n.update(background=state['background'],portraits=state['portraits'],music_resource=state['music']);n['alternatives']=sorted(result['edges'].get(id,()));n['next']=next(iter(n['alternatives']),None)
 for id,r in result['routes'].items():score['review_routes'][id]=dict(r,start_cursor=old_end,chapter_key=CHAPTER_KEY)
 assert not result['dated_routes'] and not result['menu_entries'] and not result['menu_links']
 score['terminal_messages']=sorted(set(score['terminal_messages'])|result['terminal_messages'])
 score['compatible_revisions'].append(dict(fingerprint=PREVIOUS_FINGERPRINT,identity_through=old_end,finished_cursors={}))
 first='fantasy.01007910';story['additional_starts']=[first]
 score['entry_points']={'after-story':dict(cursor=old_end,first_message=first,title=TITLE)}
 score['chapter_sections']={CHAPTER_KEY:dict(title=TITLE,review_group=REVIEW_GROUP,order=36)}
 score['persistent_flags']=permanent_names()
 score['coverage']['after01_incremental']={k:result[k] for k in ['explored_states','executed_events','completed','maximum_choices']}
 score['coverage'].update(message_count=len(story['nodes']),event_count=len(score['steps']),by_kind=dict(Counter(s['kind'] for s in score['steps'])),active_source_lines=compiler.coverage)
 score['scope']='Complete school routes; separate After Story opening through the bakery introduction before April5. Future After Story chapters remain beyond this production boundary.'
 story.update(title='学园篇与 After Story 开篇',scope=score['scope'])
 score['sources'] += [dict(file=scene+'.ss',sha256=hashlib.sha256((BASE/f'reference/original/scripts/source/{scene}.ss').read_bytes()).hexdigest()) for scene in RANGES if scene+'.ss' not in {r['file'] for r in score['sources']}]
 score['review_routes']=dict(sorted(score['review_routes'].items()))
 score['sources'] += [dict(file=name,sha256=hashlib.sha256((BASE/'reference/original/scripts/source'/name).read_bytes()).hexdigest()) for name in ['_system_title.ss','_system_dialog.ss','seen9035.ss'] if name not in {r['file'] for r in score['sources']}]
 links={tuple(row) for row in load(BASE_LINKS)}|result['message_links']
 data=dict(story=story,score=score,message_links=sorted(links,key=lambda r:(r[0],r[1],r[2] or -1)))
 cache.write_text(json.dumps(data,ensure_ascii=False)+'\n')
 return story,score,links
