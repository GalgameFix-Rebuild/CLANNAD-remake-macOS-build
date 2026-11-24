"""Incremental original Akio bakery day entered through genuine replay progress."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after84 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after84')
class AfterAkioBakeryDayTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after83-complete-v5.json');c.old_story=read('assets/story/opening-after83-complete-v5.json');c.score=read('assets/direction/opening-after84-complete-v5.json');c.story=read('assets/story/opening-after84-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all435_original_messages_769_events_162_active_voices_and_source_effects(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in(BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',t):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(435,435,769,162));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2]);self.assertTrue(n['id'].startswith('akio-after.'))
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse({'720000200','720000220','720000360'}&voices);self.assertEqual([s['kind']for s in self.steps[:7]],['chapter','scene','unsupported','prepare_scene','scene','music','message']);self.assertEqual((self.steps[1]['resource'],self.steps[1]['duration_ms'],self.steps[3]['resource']),('KURO',500,'BG007'))
  self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,4000,3000,2000,3000,3000,3000]);self.assertFalse(any(s['kind']in['wait','sound','ambient','light_gain','call','return']for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[6,3,0]);self.assertEqual(sum(s['kind']=='scene'and s.get('filter_mode')=='sepia'for s in self.steps),6);self.assertEqual(sum(s['kind']=='choice'for s in self.steps),1);self.assertEqual([o['text_id']for s in self.steps if s['kind']=='choice'for o in s['options']],[12003320,12003330])
 def test_only_original_Akio_gate_opens_and_parenting_ending_and_old_routes_stay_closed(self):
  opened=[]
  for pc,(a,b)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(a)
   for k in['target','false_target']:
    if a.get(k)==len(self.old['steps']):
     if a.get('next_scene')=='seen7200':opened.append(pc)
     else:expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  self.assertEqual(len(opened),1)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19039570':self.assertIn('akio-after.12000020',b['alternatives']);self.assertIn(a['next'],b['alternatives']);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19039570':len(self.old['steps'])});self.assertIn('fantasy.01010260',self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']=='fantasy.01010260')['next']);self.assertEqual(self.score['entry_points'],self.old['entry_points'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
 def test_actual_completed_profiles_historical_predicate_and_undated_connected_timeline(self):
  from export_timeline import validate_timeline
  profiles=read('assets/direction/after83-completion-profiles.json');proof=read('assets/direction/after83-completion-provenance.json');self.assertEqual(len(profiles),24);self.assertEqual(proof['runtime_completions'],136);self.assertEqual(proof['source_score_fingerprint'],PREVIOUS_FINGERPRINT);self.assertFalse(proof['synthetic_flags']);self.assertEqual({p['flags']['@光']for p in profiles},{8,9,10,11,12});self.assertTrue(all(p['flags']['@子育て編クリアした']==1 for p in profiles));self.assertEqual(sum(p['flags']['@光']>10 for p in profiles),10)
  case=read('assets/direction/after84-conditional-fixtures.json')['fixtures'][0];self.assertTrue(case['synthetic']);self.assertFalse(case['normal_progress_granted']);self.assertEqual(case['overrides'],{'@@２７日早苗さんとレジ打った':1});exclusive=set(case['expected_exclusive_messages'])
  for n in self.nodes:self.assertEqual(self.score['review_routes'][n['id']]['initial_flags'].get('@@２７日早苗さんとレジ打った',0),int(n['id']in exclusive))
  self.assertEqual(len(exclusive),3);self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);validate_timeline(read('assets/story/timeline-after84-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),133);self.assertEqual((self.nodes[-1]['background'],self.nodes[-1]['portraits'],self.nodes[-1]['music_resource']),('KURO',[],'BGM08D'))
 def test_four_raw_source_variants_direct_reuses_and_original_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after84/provenance.json')['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(4,3));self.assertEqual(len({r['sha256']for r in rows}),4);reuse=read('assets/art/after84-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(36,4,32,4))
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.size,(1448,1086));self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual((r['screen_top'],r['screen_bottom']),(0,720));self.assertEqual(r['source_opaque_bounds'],[232,0,1041,960])
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
