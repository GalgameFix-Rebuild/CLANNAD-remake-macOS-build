"""New true-birth chapter and the source memory movie only."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after88 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after88')
class AfterTrueBirthTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after87-complete-v5.json');c.old_story=read('assets/story/opening-after87-complete-v5.json');c.score=read('assets/direction/opening-after88-complete-v5.json');c.story=read('assets/story/opening-after88-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_original104_messages_234_events_36_active_voices_and_commented_montage_excluded(self):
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
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(104,104,234,36))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual({s['resource']for s in self.steps if s['kind']=='music'},{'BGM26A','BGM02B'});self.assertFalse(any(s['kind']in ['sound','light_gain','route_credits','call','return']for s in self.steps));self.assertFalse(any(str(s.get('resource','')).startswith(('FGMS','FGED'))for s in self.steps));self.assertNotIn('FGNG20',{s.get('resource')for s in self.steps});self.assertEqual([s['variable']for s in self.steps if s['kind']=='assign'],['@渚は助けた']);self.assertTrue(next(s for s in self.steps if s.get('node_id')=='after-story.19140430').get('wait_for_input',True));self.assertEqual(self.nodes[-1]['background'],'BG244BM')
 def test_only_old_reunion_exit_opens_and_all_prior_routes_nodes_terminal_endings_preserved(self):
  opened=[]
  for pc,(a,b)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps']):
     if a.get('next_scene')=='seen6803:#Z01':opened.append(pc)
     else:expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  self.assertEqual(len(opened),1)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19139380':self.assertEqual(b['next'],'after-story.19139400');self.assertEqual({k:v for k,v in a.items()if k not in ['next','alternatives']},{k:v for k,v in b.items()if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19139380':len(self.old['steps'])});self.assertEqual(self.score['entry_points'],self.old['entry_points'])
  for id in ['fantasy.01010260','akio-after.12010200']:self.assertIn(id,self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']==id)['next'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['persistent_flags'],self.old['persistent_flags']);self.assertIn('@渚は助けた',self.score['persistent_flags']);self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY])
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after88-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),24)
 def test_source_memory_exact_waits_clock_skip_and_localized_split_caption_texts(self):
  macro=[s for s in self.steps if s.get('macro_source',{}).get('file')=='seen9081.ss'];self.assertEqual(len(macro),63);self.assertEqual(sum(s['duration_ms']for s in macro if s['kind']=='wait'),230180);self.assertEqual([s['duration_ms']for s in macro if s['kind']=='movie'],[240000,240000]);self.assertEqual([s['duration_ms']for s in macro if s['kind']=='movie_fade_to_white'],[2400]);key=next(s for s in macro if s['kind']=='wait');self.assertEqual((key['duration_ms'],key['interruptible']),(155900,True));branch=next(s for s in macro if s['kind']=='clock_branch');self.assertEqual((branch['index'],branch['before_ms']),(0,155900));self.assertEqual(self.score['steps'][branch['target']]['kind'],'clock_reset');self.assertEqual(next(s for s in macro if s['kind']=='scene')['duration_ms'],0);self.assertEqual(next(s for s in self.steps if s['kind']=='scene'and s['source']['line']==443)['duration_ms'],500);flag=next(s for s in macro if s['kind']=='branch');self.assertEqual(flag['left'],{'variable':'@渚は助けた'});self.assertEqual(flag['right'],{'literal':1});self.assertGreater(next(i for i,s in enumerate(self.steps)if s['kind']=='assign'),max(i for i,s in enumerate(self.steps)if s['kind']=='movie'))
  captions=read('assets/story/native-captions.json');self.assertEqual(captions['SZZD20_3']['chinese']+captions['SZZD20_4']['chinese'],'这漫长旅途。');self.assertEqual(captions['SZZD20_6']['chinese']+captions['SZZD20_7']['chinese'],'与无数的光…一起。');self.assertEqual({s['resource']for s in macro if s['kind']=='graphic_caption'},{'SZZD00','SZZD10',*[f'SZZD20_{n}'for n in range(8)]})
  memory=read('assets/cinematics/memories/provenance.json');self.assertEqual((memory['frame_count'],len(memory['frames']),memory['canonical_frame_count'],memory['duration_ms'],memory['source_natural_display_ms']),(7200,7200,5434,240000,230180));self.assertEqual((memory['fps_numerator'],memory['fps_denominator']),(30,1));self.assertEqual((BASE/'assets/cinematics/memories/frames.txt').read_text().splitlines(),memory['frames']);self.assertEqual(len(set(memory['frames'])),5434);self.assertEqual(set(memory['frames']),{r['file']for r in memory['canonical_frames']});self.assertEqual(len({r['sha256']for r in memory['canonical_frames']}),5434)
  for r in memory['canonical_frames']:self.assertEqual(hashlib.sha256((BASE/'assets/cinematics/memories'/r['file']).read_bytes()).hexdigest(),r['sha256'])
  self.assertEqual(hashlib.sha256((BASE/memory['source']).read_bytes()).hexdigest(),memory['source_sha256'])
 def test_one_raw_town_CG_two_direct_birth_reuses_and_new_original_audio_bytes(self):
  reuse=read('assets/art/after88-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(3,1,2,1));rows=read('assets/art/after88/provenance.json')['assets'];self.assertEqual(len(rows),1);self.assertEqual(rows[0]['resource'],'FGNG19');self.assertTrue(rows[0]['raw_generated_png_preserved']);self.assertEqual(rows[0]['people'],[])
  for row in reuse['resources_list']:
   self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
   if not row['new']:self.assertEqual((BASE/row['output']).read_bytes(),subprocess.check_output(['git','show',read('assets/story/after88-scope.json')['previous_git_commit']+':'+row['output']]))
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {s['clip_id']for s in self.steps if s['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
