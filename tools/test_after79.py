"""Incremental original Ushio fever and missed sports day."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after79 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after79')
class AfterUshioFeverTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after78-complete-v5.json');c.old_story=read('assets/story/opening-after78-complete-v5.json');c.score=read('assets/direction/opening-after79-complete-v5.json');c.story=read('assets/story/opening-after79-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all130_original_messages_204_events_30_voices_and_exact_source_direction(self):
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
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(130,130,204,30));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],{'scene':scene,'line':line,'text_id':tid});self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','unsupported','wait','ambient','filter','light_gain','sound','call','return','portrait_schedule']for s in self.steps));self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM08D','BGM01']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[4000,3000]);self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[('@キャラ色',7),('@キャラ色',0)])
  self.assertEqual([s['kind']for s in self.steps[:5]],['chapter','music_fade','prepare_scene','scene','message']);self.assertEqual((self.steps[2]['resource'],self.steps[3]['duration_ms']),('KURO',2000));self.assertEqual(self.steps[-2]['node_id'],'after-story.19135070');self.assertEqual(RANGES,{'seen6802':(7119,7391)})
 def test_previous_training_live_finished_compatibility_and_prior_routes_immutable(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-sports-day-promise':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19133770':self.assertEqual(b['next'],'after-story.19133780');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19133770':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19133770'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19135070'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_undated_timeline_boundaries_and_only_source_required_resources(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['first_message'],'after-story.19133780');self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));validate_timeline(read('assets/story/timeline-after79-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),33)
  by={n['id']:n for n in self.nodes};self.assertEqual(by['after-story.19133780']['background'],'KURO');self.assertEqual((by['after-story.19135070']['background'],by['after-story.19135070']['portraits']),('BG044BH',[]));self.assertEqual({x for n in self.nodes for x in[n['background'],*n['portraits']]}-{'KURO'},set(read('assets/art/after79-reuse.json')['resources_list'][i]['resource']for i in range(8)));self.assertTrue(any(s.get('next_scene')=='seen6802:after-ushio-fever'for s in self.steps))
 def test_four_raw_pngs_four_direct_reuses_and_new_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after79/provenance.json')['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(4,2));reuse=read('assets/art/after79-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(8,4,4,4));scope=read('assets/story/after79-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
