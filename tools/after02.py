"""After Story April5, including its genuine inherited Tomoyo encounter branch."""
import copy,hashlib,json,sys
from pathlib import Path
from collections import Counter
from export_timeline import BASE
BASE_SCORE=BASE/'assets/direction/opening-after01-complete-v5.json'
BASE_STORY=BASE/'assets/story/opening-after01-complete-v5.json'
BASE_LINKS=BASE/'assets/direction/after01-message-links.json'
PREVIOUS_FINGERPRINT='a5675eee8d1c19ee'
CHAPTER_KEY='after-02';TITLE='After Story · 4月5日';REVIEW_GROUP=37
RANGES={'seen6800':(390,723)};NEW_SCENES=[]
PREVIOUS_BOUNDARY='after-story.19001170';NEXT_BOUNDARY='after-story.19002530'
def load(p):return json.loads(p.read_text())
def build_chapter(compiler):
 inputs=[BASE_SCORE,BASE_STORY,BASE_LINKS,Path(__file__),BASE/'tools/compile_chapters.py',BASE/'tools/chapter_commands.py',BASE/'tools/chapter_explore.py',BASE/'tools/chapter_dates.py',BASE/'tools/chapter-explorer/src/main.rs',BASE/'assets/direction/after02-review-profiles.json',BASE/'reference/original/scripts/source/seen6800.ss',BASE/'reference/original/scripts/dialogue-zh/seen6800.json',BASE/'reference/original/scripts/source/_CL_forCLANNAD.ss',BASE/'reference/original/scripts/source/_CL_sys01.inc']
 inputs+=sorted((BASE/'reference/original/localization').glob('text*.csv'));h=hashlib.sha256()
 for p in inputs:h.update(p.read_bytes())
 cache=BASE/'artifacts/after02'/f'compiled-{h.hexdigest()}.json';cache.parent.mkdir(exist_ok=True)
 if cache.exists():
  r=load(cache);return r['story'],r['score'],{tuple(row) for row in r['message_links']}
 story,score=load(BASE_STORY),load(BASE_SCORE);old_end=len(score['steps']);old_count=len(story['nodes']);entry=score['entry_points']['after-story']['cursor']
 compiler.story,compiler.score=story,score;compiler.nodes,compiler.steps=story['nodes'],score['steps'];compiler.coverage=copy.deepcopy(score['coverage']['active_source_lines'])
 compiler.reuse_message_ids=True;compiler.known_message_nodes={n['id']:n for n in story['nodes']};compiler.inline_message_tails=True;compiler.effect_only_combo_voices=True;compiler.bounded_next_scenes=set();compiler.resumable_pcm={'HOWACHA'};compiler.chapter_key=CHAPTER_KEY
 source=sys.modules[type(compiler).__module__]
 for scene,(first,last) in RANGES.items():
  if scene not in source.SCENES:source.SCENES.append(scene)
  compiler.rows[scene]={r['text_id']:r for r in load(BASE/f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
  compiler.background='CURRENT';compiler.close=False;compiler.pending_voice=None;compiler.filter_mode,compiler.pending_filter='none',None
  compiler.emit('chapter',scene,first,date=TITLE,chapter_key=CHAPTER_KEY,review_day=0)
  compiler.compile(scene,first=first,last=last)
  compiler.ends.append(compiler.emit('goto',scene,last,target=0,next_scene='seen6800:0406'))
 for s,key in compiler.fixups:s['target']=compiler.labels[key]
 for s,scene,label in compiler.calls:s['target']=compiler.labels[(scene,f'#Z{label:02d}')]
 for s in compiler.ends:s['target']=len(score['steps'])
 resumed=0
 for s in score['steps'][:old_end]:
  for key in ['target','false_target']:
   if s.get(key)==old_end:
    active=s.get('next_scene')=='seen6800:after-opening-boundary'
    s[key]=old_end if active else len(score['steps'])
    resumed+=int(active)
 assert resumed==1
 relative=copy.deepcopy(score['steps'][entry:])
 for s in relative:
  for key in ['target','false_target']:
   if key in s:assert s[key]>=entry;s[key]-=entry
 from chapter_explore import explore_native
 profiles=load(BASE/'assets/direction/after02-review-profiles.json');fixtures=[dict(p['flags'],**{'@タイトル＿モード':2}) for p in profiles]
 result=explore_native(relative,fixtures,conditional=False)
 new=story['nodes'][old_count:];ids={n['id'] for n in new};assert len(new)==133;assert ids<=result['routes'].keys()
 for n in new:
  id=n['id'];state=result['states'][id];n.update(background=state['background'],portraits=state['portraits'],music_resource=state['music']);n['alternatives']=sorted(result['edges'].get(id,()));n['next']=next(iter(n['alternatives']),None)
  score['review_routes'][id]=dict(result['routes'][id],start_cursor=entry,chapter_key=CHAPTER_KEY)
 previous=next(n for n in story['nodes'] if n['id']==PREVIOUS_BOUNDARY);previous['alternatives']=sorted(result['edges'][PREVIOUS_BOUNDARY]);previous['next']=previous['alternatives'][0]
 assert not result['dated_routes'] and not result['menu_links'] and not result['menu_entries']
 score['terminal_messages']=sorted((set(score['terminal_messages'])-{PREVIOUS_BOUNDARY})|result['terminal_messages']);assert NEXT_BOUNDARY in score['terminal_messages']
 score['compatible_revisions'].append(dict(fingerprint=PREVIOUS_FINGERPRINT,identity_through=old_end,finished_cursors={PREVIOUS_BOUNDARY:old_end}))
 score['chapter_sections'][CHAPTER_KEY]=dict(title=TITLE,review_group=REVIEW_GROUP,order=37,calendar='B0405',first_message='after-story.19001190')
 score['coverage']['after02_incremental']={k:result[k] for k in ['explored_states','executed_events','completed','maximum_choices']}
 score['coverage'].update(message_count=len(story['nodes']),event_count=len(score['steps']),by_kind=dict(Counter(s['kind'] for s in score['steps'])),active_source_lines=compiler.coverage)
 score['scope']='Complete school routes; After Story opening and complete April5, stopping before April6.';story.update(title='学园篇与 After Story',scope=score['scope'])
 score['review_routes']=dict(sorted(score['review_routes'].items()));links={tuple(row) for row in load(BASE_LINKS)}|result['message_links']
 r=dict(story=story,score=score,message_links=sorted(links,key=lambda r:(r[0],r[1],r[2] or -1)));cache.write_text(json.dumps(r,ensure_ascii=False)+'\n')
 return story,score,links
