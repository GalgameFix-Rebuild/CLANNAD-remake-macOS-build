"""Incremental earned13 true-route opening with original replay return."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after87 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after87')
class AfterTrueHillReunionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after86-complete-v5.json');c.old_story=read('assets/story/opening-after86-complete-v5.json');c.score=read('assets/direction/opening-after87-complete-v5.json');c.story=read('assets/story/opening-after87-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all70_original_messages_135_events_19_active_voices_and_source_timing(self):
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
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(70,70,135,19));self.assertEqual({n['id']for n in self.nodes},set(expected));self.assertFalse({'680300000','680300020','680300180','680300340','680300380'}&voices)
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2]);self.assertTrue(n['id'].startswith('after-story.'))
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[6000,1200]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[3000]);self.assertFalse(next(s for s in self.steps if s.get('node_id')=='after-story.19139380')['wait_for_input']);self.assertEqual(sum(s['kind']=='scene_window'and not s['close_window']for s in self.steps),3);self.assertFalse(any(s['kind']in ['assign','sound','light_gain','call','return','ambient']for s in self.steps));self.assertEqual(next(s for s in self.steps if s['kind']=='scene')['duration_ms'],2000);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='scene'][-1],5000);self.assertEqual([s['animation_ms']for s in self.steps if s['kind']=='window'and'animation_ms'in s],[1000])
 def test_exact13_gate_only_opens_and_no_call_reuses_original_scene_without_duplicate_nodes(self):
  opened=[]
  for pc,(a,b)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps']):
     if a.get('next_scene')=='seen6803':opened.append(pc)
     else:expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  self.assertEqual(len(opened),1)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19103550':self.assertIn('after-story.19138620',b['alternatives']);self.assertIn('after-story.19103580',b['alternatives']);self.assertEqual({k:v for k,v in a.items()if k not in ['next','alternatives']},{k:v for k,v in b.items()if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19103550':len(self.old['steps'])});self.assertEqual(self.score['entry_points'],self.old['entry_points'])
  for id in ['fantasy.01010260','akio-after.12010200']:self.assertIn(id,self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']==id)['next'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  jump=next(s for s in self.steps if s.get('next_scene')=='seen6802');self.assertEqual(jump['target'],190854);self.assertEqual(self.old['steps'][190854]['source'],{'file':'seen6802.ss','line':1});self.assertEqual(self.old['steps'][190854]['kind'],'chapter');self.assertEqual(self.score['coverage']['after87_incremental']['existing_source_scene_entries_reused'],{'seen6802':190854})
 def test_actual_completion_proof_extra_Yoshino_witness_and_conditional_replay_menu(self):
  from export_timeline import validate_timeline
  p=read('assets/direction/after86-completion-profiles.json');proof=read('assets/direction/after86-completion-provenance.json');self.assertEqual(len(p),10);self.assertEqual(proof['runtime_completions'],40);self.assertEqual(proof['source_score_fingerprint'],PREVIOUS_FINGERPRINT);self.assertFalse(proof['synthetic_flags']);self.assertEqual(sum(x['flags']['@光']==13 for x in p),1);self.assertEqual(sum(x['flags']['@光']==12 for x in p),9)
  witness=read('assets/direction/after87-genuine-entry-witness.json');self.assertFalse(witness['synthetic_flags']);self.assertEqual(p[witness['base_profile_index']]['flags']['@光'],12);self.assertEqual(witness['expected_entry_light'],13);self.assertEqual(witness['expected_original_reward_source'],{'file':'seen7100.ss','line':4934})
  case=read('assets/direction/after87-conditional-fixtures.json')['fixtures'][0];self.assertTrue(case['synthetic']);self.assertFalse(case['normal_progress_granted']);self.assertEqual(case['overrides'],{'@渚は助けた':1});self.assertEqual(p[case['base_profile_index']]['flags']['@光'],13);self.assertEqual(case['expected_exclusive_messages'],[])
  menu=next(s for s in self.steps if s['kind']=='choice');self.assertEqual([o['text_id']for o in menu['options']],[19138860,19138870])
  for n in self.nodes:
   flags=self.score['review_routes'][n['id']]['initial_flags'];self.assertIn(flags['@光'],[12,13]);self.assertEqual(flags.get('@渚は助けた',0),0)
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);validate_timeline(read('assets/story/timeline-after87-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),20);self.assertEqual((self.nodes[-1]['background'],self.nodes[-1]['portraits'],self.nodes[-1]['music_resource']),('SIRO',[],'BGM02B'))
 def test_four_direct_CG_reuses_no_new_PNG_and_original_voice_bytes(self):
  reuse=read('assets/art/after87-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(4,0,4,0));self.assertEqual(read('assets/art/after87/provenance.json')['assets'],[]);self.assertEqual(list((BASE/'assets/art/after87').glob('*.png')),[])
  for row in reuse['resources_list']:
   self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256']);self.assertEqual((BASE/row['output']).read_bytes(),subprocess.check_output(['git','show',read('assets/story/after87-scope.json')['previous_git_commit']+':'+row['output']]))
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {s['clip_id']for s in self.steps if s['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
