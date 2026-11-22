"""Incremental New Year visit, original choices, winter portraits and continued saves."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after42 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after42')
class AfterNewYearFamilyTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after41-complete-v5.json');c.old_story=read('assets/story/opening-after41-complete-v5.json');c.score=read('assets/direction/opening-after42-complete-v5.json');c.story=read('assets/story/opening-after42-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_355_original_messages_730_events_without_invented_choices(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(355,730));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual(sum(s['kind']=='choice'for s in self.steps),2);self.assertFalse(any(s['kind']in['call','return','light_gain']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_previous_proposal_continues_but_original_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-autumn-winter':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19061260':self.assertEqual(b['next'],'after-story.19061270');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19061260':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19061260'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19064360','after-story.19064920'});self.assertIn('after-story.19055830',self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']=='after-story.19055830')['next'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'][:-2],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);self.assertEqual([m['owner']for m in self.score['menu_entries'][-2:]],['after-story.19062140','after-story.19063420']);self.assertEqual([[o['text_id']for o in s['options']]for s in self.steps if s['kind']=='choice'],[[19062160,19062170],[19063440,19063450]])
 def test_genuine_prefixes_two_authored_menus_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertFalse(any(s['kind']=='assign'for s in self.steps))
  witness=read('assets/direction/after40-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(9)));self.assertFalse((BASE/'assets/direction/after42-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after42-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),53)
 def test_22_raw_pngs_15_reuses_and_197_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after42/provenance.json')['assets'];self.assertEqual(len(rows),22);self.assertEqual(sum(r['kind']=='sprite'for r in rows),21);self.assertEqual(sum(r['kind']=='background'for r in rows),1)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['kind']=='sprite':self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.size),[1448,1086]);self.assertEqual(list(im.getchannel('A').point(lambda n:255 if n>=128 else 0).getbbox()),r['opaque_bounds'])
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after42-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(37,22,15,22));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),197);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
