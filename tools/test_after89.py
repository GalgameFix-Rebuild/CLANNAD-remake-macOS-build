"""Incremental true-ending coda, credits and new media only."""
import json,hashlib,unittest,subprocess
from pathlib import Path
from after89 import BASE,PREVIOUS_FINGERPRINT

from chapter_test_fixture import fixture_reader
read=fixture_reader('after89')
class AfterTrueCreditsTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after88-complete-v5.json');c.score=read('assets/direction/opening-after89-complete-v5.json');c.story=read('assets/story/opening-after89-complete-v5.json');c.steps=c.score['steps'][199422:];c.nodes=c.story['nodes'][101248:]
 def test_four_exact_original_messages_and51_events_no_voice_no_light_or_final_epilogue_reward(self):
  self.assertEqual(len(self.nodes),4);self.assertEqual(len(self.steps),51);self.assertEqual([n['id']for n in self.nodes],['after-story.'+str(i)for i in range(19140440,19140480,10)]);self.assertFalse(any(s['kind']=='voice'for s in self.steps));self.assertEqual([s['variable']for s in self.steps if s['kind']=='assign'],['@オーラススタッフロール見た','@タイトル＿速さ','@タイトル＿順序','@タイトル＿フェード']);self.assertEqual(self.score['compatible_revisions'][-1]['fingerprint'],PREVIOUS_FINGERPRINT);self.assertEqual(self.steps[-1]['next_scene'],'seen6803:#Z04')
  self.assertEqual(self.steps[4]['wait_for_input'],False);self.assertEqual(self.steps[5]['duration_ms'],4000)
 def test_actual_truecredits_clock_and_first_versus_earned_prior_clear_skip(self):
  music=[s for s in self.steps if s['kind']=='music'];self.assertEqual([(s['resource'],s['fade_ms'],s['looping'])for s in music],[('BGM34',0,False)]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'and s.get('macro_source',{}).get('file')=='seen9999.ss'],[25000,255000,255000,2500,3000,2000]);self.assertEqual(next(s for s in self.steps if s['kind']=='clock_wait')['target_ms'],282000);self.assertEqual(next(s for s in self.steps if s['kind']=='clock_branch')['before_ms'],280000)
  p=read('assets/direction/after88-completion-profiles.json');self.assertEqual(len(p),2)
  for r in p:self.assertEqual(r['flags']['@光'],13);self.assertEqual(r['flags']['@渚は助けた'],1);self.assertEqual(r['flags'].get('@オーラススタッフロール見た',0),0)
  self.assertFalse(read('assets/direction/after88-completion-provenance.json')['synthetic_flags']);self.assertTrue(read('assets/direction/after89-conditional-fixtures.json')['fixtures'][0]['synthetic'])
 def test_nine_raw_new_pngs_and15_direct_existing_CGs_no_photo_copies(self):
  rows=read('assets/art/after89/provenance.json')['assets'];self.assertEqual(len(rows),9)
  from PIL import Image
  for r in rows:
   self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(BASE/r['output'])as im:self.assertLess(abs(im.width/im.height-16/9),.005);self.assertTrue(im.mode=='RGB'or im.getchannel('A').getextrema()==(255,255))
  layout=read('assets/cinematics/true-credits/layout.json');self.assertEqual(len(layout['photos']),15);self.assertEqual([r['base_resource']for r in layout['photos']][3],'FGTM01C');self.assertEqual([r['base_resource']for r in layout['photos']][5],'FGSB07D')
  for r in layout['photos']:self.assertEqual(len(r['alpha']),128*96);self.assertEqual(hashlib.sha256(subprocess.check_output(['git','show',read('assets/story/after89-scope.json')['previous_git_commit']+':'+r['canonical']])).hexdigest(),r['canonical_sha256'])
  self.assertFalse(any((BASE/'assets/cinematics/true-credits').glob('ED3*.png')));self.assertEqual(read('assets/art/after89-reuse.json')['page_png_copies'],0)
 def test_exact_original_staff_glyph_bytes_and_one_adopted_song_only(self):
  glyphs=read('assets/cinematics/true-credits/provenance.json')['glyphs'];self.assertEqual(len(glyphs),8)
  for r in glyphs:self.assertEqual((BASE/r['output']).read_bytes(),(BASE/r['reference']).read_bytes())
  audio={r['output']:r for r in read('assets/audio/provenance.json')};r=audio['assets/audio/BGM34.ogg'];self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertFalse(next(s for s in self.steps if s['kind']=='music')['looping'])
if __name__=='__main__':unittest.main()
