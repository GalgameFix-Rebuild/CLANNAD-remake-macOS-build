"""Incremental restaurant visit, photograph choice, white smoke and sepia memories."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after48 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after48')
class AfterRestaurantTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after47-complete-v5.json');c.old_story=read('assets/story/opening-after47-complete-v5.json');c.score=read('assets/direction/opening-after48-complete-v5.json');c.story=read('assets/story/opening-after48-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_623_original_messages_1180_events_menu_white_clear_and_original_voices(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    if m:=re.search(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(self.nodes),len(self.steps)),(623,1180));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual(next(n for n in self.nodes if n['id']=='after-story.19080840')['speaker'],read('reference/original/catalog/name-translations.json')['店長'])
  menus=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(menus),1);self.assertEqual([o['text']for o in menus[0]['options']],['帮助他','逃跑'])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),248)
  p=next(i for i,s in enumerate(self.steps)if s.get('node_id')=='after-story.19076830');self.assertEqual((self.steps[p-1]['kind'],self.steps[p-1]['resource'],self.steps[p-1]['duration_ms']),('scene','SIRO',0));self.assertEqual(next(n for n in self.nodes if n['id']=='after-story.19076840')['background'],'SIRO')
  self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps));self.assertEqual(len([s for s in self.steps if s['kind']=='unsupported'and s['command']=='@セピア０']),14);self.assertTrue(any(s['kind']=='scene'and s.get('filter_mode')=='sepia'for s in self.steps))
 def test_previous_job_end_continues_and_historical_routes_remain_immutable(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-job-start':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19076290':self.assertEqual(b['next'],'after-story.19076300');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19076290':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19076290'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19082600'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'][:len(self.old['menu_entries'])],self.old['menu_entries'])
 def test_genuine_prefixes_undated_navigation_and_original_photograph_flag(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')or s['kind']=='light_gain'for s in self.steps));self.assertEqual([(s['variable'],s['value'])for s in self.steps if s['kind']=='assign'],[('@同棲編・焼き増し条件に協力した',{'literal':1})]);w=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(w['synthetic']);self.assertFalse(w['normal_progress_granted']);self.assertEqual((len(w['witnesses']),len({r['profile_index']for r in w['witnesses']})),(34,11));self.assertFalse((BASE/'assets/direction/after48-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after48-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),67)
 def test_20_raw_images_55_reuses_layouts_and_new_original_audio_only(self):
  from PIL import Image
  rows=read('assets/art/after48/provenance.json')['assets'];self.assertEqual((len(rows),sum(r['kind']=='sprite'for r in rows)),(20,17));layouts={r[0]:r for line in(BASE/'assets/art/chapter-layout.tsv').read_text().splitlines()if(r:=line.split('\t'))}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.size,(1448,1086));self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(map(float,layouts[r['resource']][1:])),[*r['opaque_bounds'],r['screen_top'],r['screen_bottom']])
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after48-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(75,20,55,20));self.assertEqual(reuse['existing_explicit_renderer_binding']['BG011'],'assets/art/opening-v4/uphill.png');self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {s['clip_id']for s in self.steps if s['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
