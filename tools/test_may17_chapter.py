"""May17 original text/date boundaries, two save continuations and new media only."""
import hashlib,json,re,unittest,csv
from pathlib import Path
from may17 import BASE,NEW_SCENES,RANGES,MAY16_FINGERPRINT
from chapter_test_fixture import fixture_reader
read = fixture_reader('may17')
class May17Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-may16-complete-v5.json');c.score=read('assets/direction/opening.json');c.story=read('assets/story/opening.json');c.new=c.score['steps'][len(c.old['steps']):];c.nodes={n['id']:n for n in c.story['nodes']}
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
    part=next((p for p in n.get('parallel',[]) if p['id']==id),n);self.assertEqual(part['text'],rows[tid]['chinese']);self.assertEqual(part['source']['line'],line);self.assertEqual(self.score['review_routes'][n['id']]['day'],47)
    if n.get('parallel'):self.assertEqual(jp[n['id']]['text'],'　　'.join(rows[p['source']['text_id']]['japanese'] for p in n['parallel']))
    else:self.assertEqual(jp[id]['text'],rows[tid]['japanese'])
  self.assertEqual(len(expected),717);self.assertEqual(len(self.new),1344);self.assertEqual(expected,{n['id'] for n in self.story['nodes'][78854:]});self.assertFalse(any(s['source']['file']=='seen3514.ss' and not 2847<=s['source']['line']<=4271 for s in self.new))
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{'seen1518','seen1517:ending','seen3514:ending'})
 def test_previous_event_prefix_and_two_continuations(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY16_FINGERPRINT);self.assertEqual(r['identity_through'],157013);self.assertEqual(len(r['finished_cursors']),2);self.assertNotIn('kotomi-epilogue.03115110',r['finished_cursors'])
 def test_new_day_calendars_and_bounded_endings(self):
  self.assertFalse(any(s['kind']=='choice' for s in self.new))
  self.assertEqual({s['label'] for s in self.new if s['kind']=='calendar_start'},set())
  self.assertEqual(len([s for s in self.new if s['kind']=='calendar_start']),0)
  self.assertTrue(all(s['classification']=='nonvisual_metadata' for s in self.new if s['kind']=='unsupported'))
  self.assertIn('chapter34.fuko.04105720',self.score['terminal_messages']);self.assertIn('chapter31.ryou.02120220',self.score['terminal_messages'])
  self.assertEqual(len([s for s in self.new if s['kind']=='route_credits' and s['show']]),1)
  self.assertEqual([s['resource'] for s in self.new if s['kind']=='light_gain' and s['show']],['SHGET00'])
  revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY16_FINGERPRINT)
  for id in ['chapter31.tomoyo.05090490','chapter31.nagisa.18149930','kotomi-epilogue.03115110']:
   self.assertIn(id,self.score['terminal_messages']);self.assertNotIn(id,revision['finished_cursors'])
 def test_incremental_anchors_raw_art_and_original_voice_bytes(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may17-scope.json');validate_timeline(read('assets/story/timeline.json'),self.story,self.score,meta);old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);self.assertEqual(len(meta['scenes'])-len(old),39)
  arts=read('assets/art/may17/provenance.json')['assets'];self.assertEqual(len(arts),31);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for r in arts:self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual((BASE/r['output']).resolve(),Path(r['generated_source']).resolve())
  bound={r['resource'] for r in read('assets/art/chapter-provenance.json')}|{'CURRENT','KURO','SIRO','AKA','BG011'}
  for s in self.new:
   if s['kind'] in ['scene','prepare_scene']:self.assertIn(s['resource'],bound);self.assertTrue(set(s.get('portraits',[]))<=bound)
  voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-{s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};self.assertEqual(len(voices),213);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
