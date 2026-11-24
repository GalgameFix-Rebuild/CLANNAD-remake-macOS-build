"""Incremental original resignation and father's decision,with a no-copy art alias."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after80 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after80')
class AfterFatherDecisionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after79-complete-v5.json');c.old_story=read('assets/story/opening-after79-complete-v5.json');c.score=read('assets/direction/opening-after80-complete-v5.json');c.story=read('assets/story/opening-after80-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all147_original_messages_232_events_44_voices_and_exact_source_direction(self):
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
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(147,147,232,44));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],{'scene':scene,'line':line,'text_id':tid});self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','unsupported','wait','ambient','filter','light_gain','sound','call','return','portrait_schedule']for s in self.steps));self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM18A']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[2000,2000]);self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[('@キャラ色',3),('@キャラ色',0)])
  self.assertEqual([s['kind']for s in self.steps[:6]],['chapter','prepare_scene','scene','prepare_scene','scene','message']);self.assertEqual((self.steps[1]['resource'],self.steps[2]['duration_ms'],self.steps[3]['resource']),('KURO',2000,'BG048'));self.assertEqual(self.steps[-2]['node_id'],'after-story.19136540');self.assertEqual(RANGES,{'seen6802':(7392,7698)})
 def test_previous_fever_live_finished_compatibility_and_prior_routes_immutable(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-ushio-fever':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19135070':self.assertEqual(b['next'],'after-story.19135080');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19135070':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19135070'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19136540'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_undated_connected_timeline_and_source_required_resources(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['first_message'],'after-story.19135080');self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));validate_timeline(read('assets/story/timeline-after80-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'))
  by={n['id']:n for n in self.nodes};self.assertEqual(by['after-story.19135080']['background'],'BG048');self.assertEqual((by['after-story.19136540']['background'],by['after-story.19136540']['portraits']),('BG033',['CGAK20']));self.assertEqual({x for n in self.nodes for x in[n['background'],*n['portraits']]}-{'KURO'},set(r['resource']for r in read('assets/art/after80-reuse.json')['resources_list']));self.assertTrue(any(s.get('next_scene')=='seen6802:after-father-decision'for s in self.steps))
 def test_identical_source_alias_no_new_pngs_and_exact_existing_art_voice_bytes(self):
  from PIL import Image
  art=read('assets/art/after80/provenance.json');rows=art['assets'];self.assertEqual((len(rows),art['newly_generated_images'],art['physical_aliases']),(1,0,1));reuse=read('assets/art/after80-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(13,1,12,0));scope=read('assets/story/after80-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old};row=rows[0];self.assertEqual(row['physical_alias_of'],'BG044BN1');self.assertEqual((row['output'],row['sha256']),(catalog['BG044BN1']['output'],catalog['BG044BN1']['sha256']));self.assertFalse(list((BASE/'assets/art/after80').glob('*.png')))
  with Image.open(BASE/row['reference'])as x,Image.open(BASE/catalog['BG044BN1']['reference'])as y:self.assertEqual(x.convert('RGBA').tobytes(),y.convert('RGBA').tobytes())
  for row in reuse['resources_list']:
   self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
