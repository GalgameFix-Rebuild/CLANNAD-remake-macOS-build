"""Incremental holding-on conditional, bedside CG and original white tail."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after66 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after66')
class AfterHoldingOnTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after65-complete-v5.json');c.old_story=read('assets/story/opening-after65-complete-v5.json');c.score=read('assets/direction/opening-after66-complete-v5.json');c.story=read('assets/story/opening-after66-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_74_original_messages_100_events_2_voices_and_no_invented_effects(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():rows[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    if m:=re.search(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(self.nodes),len(self.steps)),(74,100));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),2);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','sound','ambient']for s in self.steps))
  metadata=[x for x in self.steps if x['kind']=='unsupported'];self.assertEqual([(x['command'],x['classification'])for x in metadata],[('@WINDOW_CLOSE_OFF','nonvisual_metadata')]*3)
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19102820','FGNG15C'),('19102880','FGNG15C'),('19102920','FGNG15C'),('19103040','FGNG15C'),('19103120','FGNG15C'),('19103130','FGNG15B'),('19103170','FGNG15B'),('19103180','FGNG15D'),('19103250','FGNG15D'),('19103260','FGNG15E'),('19103550','FGNG15E')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  self.assertTrue(all(not n['portraits']for n in self.nodes));self.assertEqual(voices,{'680115520','680115540'});self.assertNotIn('680115560',voices);self.assertFalse(any(x['kind']=='music'for x in self.steps))
  scenes=[x for x in self.steps if x['kind']=='scene'];self.assertEqual([(x['effect_id'],x['duration_ms'],x['close_window'])for x in scenes],[(3,1000,False),(0,500,False),(4,2000,False),(5,5000,False)])
  self.assertEqual([x['duration_ms']for x in self.steps if x['kind']=='wait'],[500]);self.assertEqual([x['animation_ms']for x in self.steps if x['kind']=='window'and'animation_ms'in x],[1000]);self.assertEqual(self.steps[-1]['next_scene'],'seen6801:after-holding-on');self.assertLessEqual(max(x['source']['line']for x in self.steps),5054)
 def test_previous_first_cry_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-first-cry':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19102800':self.assertEqual(b['next'],'after-story.19102820');self.assertEqual(b['alternatives'],['after-story.19102820','after-story.19102880']);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19102800':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19102800'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19103550'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after66-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after66-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),22)
 def test_two_raw_opaque_images_reuse_original_voice_and_isolated_predicate(self):
  from PIL import Image
  rows=read('assets/art/after66/provenance.json')['assets'];self.assertEqual({r['resource']for r in rows},{'FGNG15B','FGNG15D'});self.assertEqual(len(rows),2)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertFalse(r['alpha']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after66-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(4,2,2,2));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for r in reuse['resources_list']:
   if not r['new']:self.assertEqual(r['output'],'assets/art/after65/'+r['resource']+'.png')
  voices={x['clip_id']for x in self.steps if x['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
  fixture=read('assets/direction/after66-conditional-fixtures.json')['fixtures'];self.assertEqual(len(fixture),1);self.assertTrue(fixture[0]['synthetic']);self.assertFalse(fixture[0]['normal_progress_granted']);self.assertEqual(fixture[0]['overrides'],{'@光':13});self.assertEqual(len(fixture[0]['expected_skipped_messages']),6)
  self.assertTrue(self.score['coverage']['after66_incremental']['inspection_routes_genuine_only'])
  for n in self.nodes:self.assertLess(self.score['review_routes'][n['id']]['initial_flags'].get('@光',0),13)
if __name__=='__main__':unittest.main()
