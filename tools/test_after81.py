"""Incremental original hospital conversation,all art directly reused."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after81 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after81')
class AfterTownAndFamilyTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after80-complete-v5.json');c.old_story=read('assets/story/opening-after80-complete-v5.json');c.score=read('assets/direction/opening-after81-complete-v5.json');c.story=read('assets/story/opening-after81-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all65_original_messages_100_events_19_voices_and_exact_source_direction(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',t):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(65,65,100,19));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],{'scene':scene,'line':line,'text_id':tid});self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','unsupported','wait','ambient','filter','light_gain','sound','call','return','portrait_schedule','assign','music_fade']for s in self.steps));self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM18B']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[]);self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[])
  self.assertEqual([s['kind']for s in self.steps[:3]],['chapter','scene','message']);self.assertEqual((self.steps[1]['resource'],self.steps[1]['duration_ms']),('KURO',500));self.assertEqual(self.steps[-2]['node_id'],'after-story.19137190');self.assertEqual(RANGES,{'seen6802':(7699,7835)})

 def test_previous_fever_live_finished_compatibility_and_prior_routes_immutable(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-father-decision':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19136540':self.assertEqual(b['next'],'after-story.19136550');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19136540':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19136540'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19137190'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_undated_connected_timeline_and_source_required_resources(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['first_message'],'after-story.19136550');self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));validate_timeline(read('assets/story/timeline-after81-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'))
  by={n['id']:n for n in self.nodes};self.assertEqual(by['after-story.19136550']['background'],'KURO');self.assertEqual((by['after-story.19137190']['background'],by['after-story.19137190']['portraits']),('BG040',[]));self.assertEqual({x for n in self.nodes for x in[n['background'],*n['portraits']]}-{'KURO'},set(r['resource']for r in read('assets/art/after81-reuse.json')['resources_list']));self.assertTrue(any(s.get('next_scene')=='seen6802:after-town-and-family'for s in self.steps))
 def test_new_hospital_background_two_direct_reuses_and_original_voice_bytes(self):
  from PIL import Image
  art=read('assets/art/after81/provenance.json');self.assertEqual((len(art['assets']),art['newly_generated_images'],art['new_logical_resources']),(1,1,1));row=art['assets'][0];self.assertEqual(row['resource'],'BG040');self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256']);self.assertTrue(Path(row['generated_source']).is_symlink());self.assertEqual(Path(row['generated_source']).resolve(),BASE/row['output'])
  with Image.open(BASE/row['output'])as im:self.assertEqual(list(im.size),row['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  reuse=read('assets/art/after81-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(3,1,2,1));scope=read('assets/story/after81-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']));self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
