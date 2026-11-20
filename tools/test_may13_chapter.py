"""New May13 source, exact previous cursor interfaces and new media only."""
import hashlib,json,re,unittest
from pathlib import Path
from may13 import BASE,NEW_SCENES,HELPER_SOURCES,MAY12_FINGERPRINT
read=lambda p:json.loads((BASE/p).read_text())
class May13Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-may12-complete-v5.json');c.score=read('assets/direction/opening.json');c.story=read('assets/story/opening.json');c.new=c.score['steps'][len(c.old['steps']):];c.nodes={n['id']:n for n in c.story['nodes']}
 def test_all_six_original_scripts_bilingual_and_date_boundaries(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set()
  for scene in NEW_SCENES+HELPER_SOURCES:
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
   for line,text in tokens(scene):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);id=message_id(scene,tid);expected.add(id);n=self.nodes[id];self.assertEqual(n['text'],rows[tid]['chinese']);self.assertEqual(jp[id]['text'],rows[tid]['japanese']);self.assertEqual(n['source']['line'],line);self.assertEqual(self.score['review_routes'][id]['day'],43)
  self.assertEqual(len(expected),1433);self.assertEqual(len(self.new),2865);self.assertEqual(expected,{n['id'] for n in self.story['nodes'][73888:]})
  self.assertEqual(len([s for s in self.new if s['kind']=='calendar_start']),3);self.assertFalse(any(s['kind']=='calendar_start' and s['source']['file'] in ['seen4513.ss','seen6513.ss','seen4800.ss'] for s in self.new));self.assertFalse(any(s['kind']=='choice' for s in self.new))
 def test_prefix_compatibility_and_github_size(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY12_FINGERPRINT);self.assertEqual(r['identity_through'],147715);self.assertEqual(len(r['finished_cursors']),5);self.assertIn('chapter28.tomoyo.05078150',r['finished_cursors']);self.assertIn('chapter28.tomoyo.05078150',next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='9bba79ac825b1c40')['finished_cursors']);self.assertLess((BASE/'assets/direction/opening.json').stat().st_size,100*1024*1024)
 def test_letter_source_timing_original_typography_and_private_clothes_light(self):
  clocks=[s for s in self.new if s['kind']=='clock_start'];self.assertEqual(len(clocks),2);self.assertEqual(len([s for s in self.new if s['kind']=='clock_wait']),38);self.assertEqual(len([s for s in self.new if s['kind']=='graphic_caption']),35)
  self.assertTrue(any(s['kind']=='clock_wait' and s['target_ms']==137000 for s in self.new));self.assertTrue(any(s['kind']=='music' and s['resource']=='BGM05C' and not s['looping'] for s in self.new));self.assertEqual([s['resource'] for s in self.new if s['kind']=='light_gain' and s['show']],['SHGET01'])
  for r in read('assets/cinematics/kotomi-letter/provenance.json'):
   self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertTrue((BASE/r['reference']).is_symlink());self.assertEqual((BASE/r['reference']).resolve(),(BASE/r['output']).resolve())
 def test_new_media_raw_bytes_and_timeline(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may13-scope.json');validate_timeline(read('assets/story/timeline.json'),self.story,self.score,meta);old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);self.assertEqual(len(meta['scenes'])-len(old),47)
  arts=read('assets/art/may13/provenance.json')['assets'];self.assertEqual(len(arts),22);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for r in arts:self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual((BASE/r['output']).resolve(),Path(r['generated_source']).resolve())
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(voices),580);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
