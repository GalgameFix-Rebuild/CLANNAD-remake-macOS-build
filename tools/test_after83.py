"""Incremental complete fantasy XII, original PCM song and parenting completion."""
import copy,csv,json,re,hashlib,subprocess,unittest,wave
from pathlib import Path
from after83 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after83')
class AfterFantasyFarewellTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after82-complete-v5.json');c.old_story=read('assets/story/opening-after82-complete-v5.json');c.score=read('assets/direction/opening-after83-complete-v5.json');c.story=read('assets/story/opening-after83-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all197_original_messages_253_events_complete_call_return_and_clear(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in(BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={}
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
  self.assertEqual((len(expected),len(self.nodes),len(self.steps)),(197,197,253));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2]);self.assertIsNone(n['voice'])
  self.assertFalse(any(s['kind']in['voice','choice','sound','light_gain']for s in self.steps));self.assertEqual([(s['scene_file'],s['entry'])for s in self.steps if s['kind']=='call'],[('seen6900',12)]);self.assertEqual(sum(s['kind']=='return'for s in self.steps),1)
  self.assertEqual(self.steps[2]['variable'],'@子育て編クリアした');self.assertEqual(self.steps[2]['value'],{'literal':1});self.assertEqual(self.steps[3]['duration_ms'],2000);self.assertEqual(self.steps[7]['next_scene'],'seen6802:ending');self.assertEqual(self.steps[-2]['kind'],'return');self.assertEqual(self.steps[-3].get('style'),'normal');self.assertEqual([(s['command'],s['classification'])for s in self.steps if s['kind']=='unsupported'],[('@SET_TITLE(01008290, ,幻想世界)','nonvisual_metadata')])
 def test_previous_routes_and_finished_boundary_are_preserved(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-winter-journey':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19138580':self.assertEqual(b['next'],'fantasy.01008300');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19138580':len(self.old['steps'])});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'fantasy.01010260'});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19138580'})
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);self.assertIn('@子育て編クリアした',self.score['persistent_flags'])
 def test_source_fantasy_title_song_channel_volumes_and_farewell_timing(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);validate_timeline(read('assets/story/timeline-after83-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'))
  self.assertEqual([(s['number'],s['white_out'])for s in self.steps if s['kind']=='fantasy_title'],[(12,True)]);self.assertEqual([(s['volume'],s['duration_ms'])for s in self.steps if s['kind']=='music_volume'],[(150,5000),(255,5000)]);self.assertEqual([(s['channel'],s['volume'])for s in self.steps if s['kind']=='ambient_volume'],[(15,180),(15,255)]);self.assertEqual([(s['resource'],s['channel'],s['fade_ms'])for s in self.steps if s['kind']=='ambient'],[('DANGO',15,0)]);self.assertEqual([(s['channel'],s['duration_ms'])for s in self.steps if s['kind']=='ambient_fade'],[(15,5000),(15,100)]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[7000])
  macro=[s for s in self.steps if s.get('source')==dict(file='seen6900.ss',line=1632)];self.assertEqual([s['duration_ms']for s in macro if s['kind']=='wait'],[1320,2400,4010,2600,2700]);self.assertEqual([(s['index'],s['duration_ms'])for s in macro if s['kind']=='caption_clear'],[(14,2250),(15,2700)]);self.assertEqual([s['resource']for s in macro if s['kind']=='graphic_caption'],['SPAPA00','SPAPA10']);cards=read('assets/story/native-captions.json');self.assertEqual(cards['SPAPA00']['chinese'],'…再见了…');self.assertEqual(cards['SPAPA10']['chinese'],'…爸爸…');self.assertEqual(cards['SPAPA10']['japanese'],'…パパっ…')
 def test_existing_snow_and_music_reused_and_DANGO_original_WAV_bytes(self):
  scope=read('assets/story/after83-scope.json');rev=scope['previous_git_commit'];reuse=read('assets/art/after83-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(1,0,1,0));p=BASE/'assets/art/opening-v3/snow.png';self.assertEqual(p.read_bytes(),subprocess.check_output(['git','show',rev+':assets/art/opening-v3/snow.png']));self.assertFalse((BASE/'assets/art/after83/BG300.png').exists());self.assertEqual(read('assets/art/after83/provenance.json')['assets'],[])
  p=BASE/'assets/audio/effect-DANGO.wav';self.assertEqual(p.read_bytes(),(BASE/'reference/original/audio/sfx/DANGO.wav').read_bytes())
  with wave.open(str(p))as f:self.assertGreater(f.getnframes(),0);self.assertGreater(f.getframerate(),0)
  self.assertEqual({n['background']for n in self.nodes},{'SIRO','BG300'});self.assertTrue(all(not n['portraits']for n in self.nodes));self.assertTrue(all(n['music_resource']=='BGM26A'for n in self.nodes))
if __name__=='__main__':unittest.main()
