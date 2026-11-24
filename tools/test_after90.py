"""Only the original epilogue, final voiced captions and directly affected saves."""
import csv,json,hashlib,re,unittest,subprocess
from pathlib import Path
from after90 import BASE,PREVIOUS_FINGERPRINT

from chapter_test_fixture import fixture_reader
read=fixture_reader('after90')
class AfterEpilogueTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after89-complete-v5.json');c.score=read('assets/direction/opening-after90-complete-v5.json');c.story=read('assets/story/opening-after90-complete-v5.json');c.steps=c.score['steps'][199473:];c.nodes=c.story['nodes'][101252:]
 def test_original129_messages_408events_133voices_and_source_exit(self):
  from compile_chapters import tokens
  expected=[];voices=[]
  for line,t in tokens('seen6803',668,1283):
   expected+=re.findall(r'@mes\(\s*(\d+)',t);voices+=re.findall(r'@KOE2?\(\s*(\d+)',t)
  self.assertEqual(len(self.nodes),129);self.assertEqual(len(self.steps),408);self.assertEqual([n['id']for n in self.nodes],['after-story.'+s for s in expected]);self.assertEqual([s['clip_id']for s in self.steps if s['kind']=='voice'],voices);self.assertEqual(len(voices),133);self.assertEqual(self.nodes[-1]['id'],'after-story.19141800');self.assertEqual([s['variable']for s in self.steps if s['kind']=='assign'],['@トゥルーエンドを見た','@タイトル＿速さ','@タイトル＿順序','@タイトル＿フェード'])
 def test_conditional_finished_continuation_and_actual_two_parent_profiles(self):
  rev=self.score['compatible_revisions'][-1];self.assertEqual(rev['fingerprint'],PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{});self.assertEqual(rev['conditional_finished_cursors'],{'after-story.19140470':dict(cursor=199473,variable='@子育て編で風子来訪',equals=1)})
  profiles=read('assets/direction/after89-completion-profiles.json');self.assertEqual(len(profiles),2)
  for p in profiles:self.assertEqual(p['flags']['@光'],13);self.assertEqual(p['flags']['@渚は助けた'],1);self.assertEqual(p['flags']['@子育て編で風子来訪'],1);self.assertEqual(p['flags']['@オーラススタッフロール見た'],1)
  self.assertFalse(read('assets/direction/after89-completion-provenance.json')['synthetic_flags'])
 def test_seven_white_native_captions_source_voice_and_nature_alias_timing(self):
  captions=read('assets/story/native-captions.json');text={}
  with(BASE/'reference/original/localization/text20.dbs.csv').open(encoding='utf-8-sig')as f:
   for row in csv.reader(f):
    if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  for i in range(7):
   c=captions[f'FGMS{35+i}'];row=text[20002480+10*i];self.assertEqual((c['chinese'],c['japanese'],c['color']),(row[3],row[2],[255,255,255]));self.assertFalse(any((BASE/'assets/art').glob('**/'+f'FGMS{35+i}*.png')))
  voices=[s for s in self.steps if s['kind']=='voice'and s.get('caption_voice')];self.assertEqual([s['clip_id']for s in voices],[f'800000{i:03}'for i in range(720,841,20)]);self.assertTrue(all(s['effect_only']for s in voices));self.assertEqual([(s['resource'],s['channel'])for s in self.steps if s['kind']=='ambient'],[('SIZEN',0)]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='ambient_fade'],[4000]);self.assertTrue((BASE/'assets/audio/effect-SIZEN.wav').is_symlink());self.assertEqual((BASE/'assets/audio/effect-SIZEN.wav').resolve(),(BASE/'assets/audio/nature.wav').resolve())
 def test_one_raw_sprite_source_geometry_17_reuse_and133_exact_voice_bytes(self):
  from PIL import Image
  r=read('assets/art/after90/provenance.json')['assets'];self.assertEqual(len(r),1);r=r[0];self.assertEqual(r['resource'],'CGKO15');self.assertTrue(r['raw_generated_png_preserved']);self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
  with Image.open(BASE/r['output'])as im:self.assertEqual(im.size,(1448,1086));self.assertEqual(im.getchannel('A').getextrema(),(0,255))
  reuse=read('assets/art/after90-reuse.json');self.assertEqual((reuse['new'],reuse['reused'],reuse['page_png_copies']),(1,17,0))
  for r in reuse['resources_list']:
   self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
   if not r['new']:self.assertEqual((BASE/r['output']).read_bytes(),subprocess.check_output(['git','show',read('assets/story/after90-scope.json')['previous_git_commit']+':'+r['output']]))
  for id in{s['clip_id']for s in self.steps if s['kind']=='voice'}:self.assertEqual((BASE/f'assets/audio/voice-{id}.ogg').read_bytes(),(BASE/f'reference/original/audio/voice/z{id[:4]}_{int(id[4:])}.ogg').read_bytes())
if __name__=='__main__':unittest.main()
