"""Incremental autumn/winter montage, continued saves and winter prop variants."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after43 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after43')
class AfterWinterIllnessTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after42-complete-v5.json');c.old_story=read('assets/story/opening-after42-complete-v5.json');c.score=read('assets/direction/opening-after43-complete-v5.json');c.story=read('assets/story/opening-after43-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_98_original_messages_187_events_and_no_invented_choices(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps)),(98,187));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertFalse(any(s['kind']in['choice','call','return','light_gain']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_both_previous_new_year_endings_continue_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-new-year':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  boundaries={'after-story.19064360','after-story.19064920'}
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']in boundaries:self.assertEqual(b['next'],'after-story.19064930');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps'])for id in boundaries});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19065900'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_nine_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'and s['variable']=='@キャラ色'],[7,0,9,0]);self.assertFalse(any(s['kind']=='light_gain'for s in self.steps));witness=read('assets/direction/after40-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(9)));self.assertFalse((BASE/'assets/direction/after43-prefix-witnesses.json').exists());self.assertEqual(sum(s['kind']=='choice'for s in self.old['steps'][-730:]),2)
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after43-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),21)
 def test_four_raw_winter_backgrounds_eight_reuses_and_34_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after43/provenance.json')['assets'];self.assertEqual({r['resource']for r in rows},{'BG241N','BG244A','BG244AN1','BG244AY'});self.assertEqual(len(rows),4)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after43-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(12,4,8,4));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),34);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
