"""The three audited school-route gaps: authored text, migration and new media."""
import csv,hashlib,json,re,unittest
from pathlib import Path
from school_routes import BASE,RANGES,NEW_SCENES,MAY18_FINGERPRINT

from chapter_test_fixture import fixture_reader
read=fixture_reader('school-routes')
class SchoolRouteTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-may18-complete-v5.json');c.score=read('assets/direction/opening-school-routes-complete-v5.json');c.story=read('assets/story/opening-school-routes-complete-v5.json');c.new=c.score['steps'][159111:];c.nodes={n['id']:n for n in c.story['nodes']}
 def test_exact_original_text_and_all_active_suffix_messages(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  excluded={(r['source']['scene'],r['source']['text_id']) for r in self.score['coverage']['excluded_source_messages']};expected=set();parts={p['id']:p for n in self.story['nodes'] for p in n.get('parallel',[n])}
  for scene in list(RANGES)+NEW_SCENES:
   for line,text in tokens(scene,*RANGES.get(scene,(1,100000))):
    m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1])
    if (scene,tid) in excluded:continue
    id=message_id(scene,tid);self.assertIn(id,parts);part=parts[id];self.assertEqual(part['text'],rows[tid][3] or rows[tid][2]);self.assertEqual(part['source']['line'],line);expected.add(id)
  actual={p['id'] for n in self.story['nodes'][79957:] for p in n.get('parallel',[n])}
  self.assertTrue(actual<=expected);self.assertEqual(len(self.story['nodes'])-79957,4077);self.assertEqual(len(self.new),8448)
 def test_only_three_old_finished_positions_resume(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=dict(a)
   if a['kind']=='goto' and a['target']==159111:expected['target']=b['target']
   self.assertEqual(expected,b)
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY18_FINGERPRINT);self.assertEqual(r['identity_through'],159111);self.assertEqual(set(r['finished_cursors']),{'misae.10014760','kappei.11007750','nagisa-departure.18109270'})
  self.assertEqual(set(self.old['terminal_messages'])-set(r['finished_cursors']),set(self.old['terminal_messages'])&set(self.score['terminal_messages']))
  self.assertTrue({'misae.10027710','kappei.11032260','nagisa-departure.18110330','yukimura-ending.09002590'}<=set(self.score['terminal_messages']))
 def test_source_barriers_cards_and_native_effects(self):
  waits=[s for s in self.new if s['kind']=='voice_wait'];self.assertEqual(len(waits),7);self.assertTrue(all(not s['interruptible'] for s in waits))
  self.assertTrue(any(s['kind']=='scene' and s.get('filter_mode')=='dark:96' for s in self.new))
  self.assertTrue(any(s['kind']=='portrait_motion' and s['motion']=='tremble0' and s['duration_ms']==96 for s in self.new))
  cards=read('assets/story/native-captions.json');self.assertTrue({'FGMS23','KAPPEI_THANKS','KAPPEI_REUNION',*[f'FGMS{i:02d}' for i in list(range(1,10))+list(range(11,23))]}<=cards.keys())
  actual={p for s in self.new for p in s.get('portraits',[]) if p.startswith('FGMS')};self.assertEqual(actual,{f'FGMS{i:02d}' for i in list(range(1,10))+list(range(11,23))})
  self.assertTrue(actual<=cards.keys());self.assertEqual({s['resource'] for s in self.new if s['kind']=='graphic_caption' and s['resource'].startswith('KAPPEI')},{'KAPPEI_THANKS','KAPPEI_REUNION'})
  self.assertFalse(any(s['classification']!='nonvisual_metadata' for s in self.new if s['kind']=='unsupported'))
 def test_new_media_have_one_canonical_file_and_original_audio(self):
  arts=read('assets/art/school-routes/provenance.json')['assets'];self.assertEqual(len(arts),55);manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')}
  for r in arts:
   self.assertEqual(manifest[r['resource']],r);self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
   self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(voices),2364);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
 def test_timeline_and_navigation_include_the_new_route_sections(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/school-routes-scope.json');tl=read('assets/story/timeline-school-routes-complete-v5.json');validate_timeline(tl,self.story,self.score,meta)
  added=meta['scenes'][scope['previous_scene_anchors']:];self.assertEqual(len(added),90);self.assertEqual({s['script'] for s in added},set(RANGES)|set(NEW_SCENES));self.assertTrue(all(s['entry_message'] in self.nodes for s in added))
  checkpoints=read('assets/story/checkpoints.json');self.assertTrue({s['entry_message'] for s in added}<={e['node_id'] for e in checkpoints})
if __name__=='__main__':unittest.main()
