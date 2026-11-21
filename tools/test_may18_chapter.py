"""May18 original text/date boundaries, two save continuations and new media only."""
import hashlib,json,re,unittest,csv
from pathlib import Path
from may18 import BASE,NEW_SCENES,RANGES,MAY17_FINGERPRINT
from chapter_test_fixture import fixture_reader
read = fixture_reader('may18')
class May18Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-may17-complete-v5.json');c.score=read('assets/direction/opening.json');c.story=read('assets/story/opening.json');c.new=c.score['steps'][len(c.old['steps']):];c.nodes={n['id']:n for n in c.story['nodes']}
 def test_all_original_text_and_exact_shared_script_boundary(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set();official={}
  for file in (BASE/'reference/original/localization').glob('text*.csv'):
   with file.open(encoding='utf-8-sig') as handle:
    for row in csv.reader(handle):
     if len(row)>=5 and row[-1].isdigit():official[int(row[-1])]=dict(chinese=row[3] or row[2],japanese=row[2])
  for scene in NEW_SCENES+list(RANGES):
   rows=official
   for line,text in tokens(scene,*RANGES.get(scene,(1,100000))):
    m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);id=message_id(scene,tid);n=self.nodes.get(id) or next(n for n in self.story['nodes'] if any(p['id']==id for p in n.get('parallel',[])));expected.add(n['id'])
    part=next((p for p in n.get('parallel',[]) if p['id']==id),n);self.assertEqual(part['text'],rows[tid]['chinese']);self.assertEqual(part['source']['line'],line);self.assertEqual(self.score['review_routes'][n['id']]['day'],48)
    if n.get('parallel'):self.assertEqual(jp[n['id']]['text'],'　　'.join(rows[p['source']['text_id']]['japanese'] for p in n['parallel']))
    else:self.assertEqual(jp[id]['text'],rows[tid]['japanese'])
  self.assertEqual(len(expected),386);self.assertEqual(len(self.new),754);self.assertEqual(expected,{n['id'] for n in self.story['nodes'][79571:]});self.assertTrue(all(s["source"]["file"]=="seen1518.ss" for s in self.new))

 def test_previous_event_prefix_and_one_continuation(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY17_FINGERPRINT);self.assertEqual(r['identity_through'],158357);self.assertEqual(len(r['finished_cursors']),1);self.assertNotIn('kotomi-epilogue.03115110',r['finished_cursors'])
 def test_new_day_calendars_and_bounded_endings(self):
  self.assertFalse(any(s['kind']=='choice' for s in self.new))
  self.assertEqual({s['label'] for s in self.new if s['kind']=='calendar_start'},set())
  self.assertEqual(len([s for s in self.new if s['kind']=='calendar_start']),0)
  self.assertTrue(all(s['classification']=='nonvisual_metadata' for s in self.new if s['kind']=='unsupported'))
  self.assertIn('chapter34.fuko.04105720',self.score['terminal_messages']);self.assertIn('chapter31.ryou.02120220',self.score['terminal_messages'])
  self.assertEqual(len([s for s in self.new if s['kind']=='route_credits' and s['show']]),1)
  revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY17_FINGERPRINT)
  for id in ['chapter31.tomoyo.05090490','chapter31.nagisa.18149930','kotomi-epilogue.03115110','chapter34.fuko.04105720','chapter31.ryou.02120220']:
   self.assertIn(id,self.score['terminal_messages']);self.assertNotIn(id,revision['finished_cursors'])
  self.assertIn('chapter35.fuko.04110320',self.score['terminal_messages']);self.assertIn('chapter35.fuko.04110710',self.score['terminal_messages'])
  groups=[n for n in self.story['nodes'][79571:] if n.get('parallel')];self.assertEqual(len(groups),2)
  self.assertEqual({n['speaker'] for n in groups},{'朋也 / 春原 / 渚','朋也 / 春原 / 古河'})
  for n in groups:self.assertEqual(len(n['parallel']),3);self.assertEqual({p['voice'] for p in n['parallel']},{'151803000'})
  thanks=next(s for s in self.new if s['kind']=='voice' and s['clip_id']=='800000700');self.assertTrue(thanks['effect_only']);self.assertIsNone(self.nodes['chapter35.fuko.04107980'].get('voice'))
 def test_incremental_anchors_raw_art_and_original_voice_bytes(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may18-scope.json');validate_timeline(read('assets/story/timeline.json'),self.story,self.score,meta);old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);self.assertEqual(len(meta['scenes'])-len(old),30)
  arts=read('assets/art/may18/provenance.json')['assets'];self.assertEqual(len(arts),10);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for r in arts:self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual((BASE/r['output']).resolve(),Path(r['generated_source']).resolve())
  bound={r['resource'] for r in read('assets/art/chapter-provenance.json')}|{'CURRENT','KURO','SIRO','AKA','BG011','FGMS23'}
  for s in self.new:
   if s['kind'] in ['scene','prepare_scene']:self.assertIn(s['resource'],bound);self.assertTrue(set(s.get('portraits',[]))<=bound)
  voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-{s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};self.assertEqual(len(voices),160);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
