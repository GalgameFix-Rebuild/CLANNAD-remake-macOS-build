"""The three restored source lines and their direct branch/timeline/save interfaces."""
import copy,json,hashlib,unittest,subprocess
from pathlib import Path
from export_timeline import BASE

def read(p):return json.loads((BASE/p).read_text())
class CommonEndingCompletionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):c.old=read('assets/direction/opening-after90-complete-v5.json');c.score=read('assets/direction/opening-school-ending-complete-v5.json');c.oldstory=read('assets/story/opening-after90-complete-v5.json');c.story=read('assets/story/opening-school-ending-complete-v5.json')
 def test_three_original_lines_one_shared_body_two_original_guarded_sites(self):
  from compile_chapters import tokens
  self.assertEqual(len(self.story['nodes'])-len(self.oldstory['nodes']),3);self.assertEqual(len(self.score['steps'])-len(self.old['steps']),4);self.assertEqual([n['source']['text_id']for n in self.story['nodes'][-3:]],[90780,90790,90800]);self.assertEqual([n['source']['line']for n in self.story['nodes'][-3:]],[83,84,85]);self.assertEqual([s['kind']for s in self.score['steps'][-4:]],['message','message','message','return'])
  self.assertEqual(self.score['coverage']['school-ending-completion']['restored_guarded_copies'],[65194,132857])
  for pc in[65194,132857]:
   self.assertEqual(self.score['steps'][pc]['kind'],'call');self.assertEqual(self.score['steps'][pc]['target'],199881);self.assertEqual(self.score['steps'][pc-1]['left'],dict(variable='@勝平バッド'));self.assertEqual(self.score['steps'][pc-1]['false_target'],pc+1)
  self.assertTrue(all(n['voice']is None and n['portraits']==[]and n['background']=='BG009'for n in self.story['nodes'][-3:]))
 def test_existing_prefix_only_calls_and_old_terminal_destinations_change(self):
  for i,(old,new)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(old)
   for key in['target','false_target']:
    if expected.get(key)==199881:expected[key]=199885
   if i in[65194,132857]:expected.update(kind='call',target=199881,restores_original_source_lines=[83,84,85])
   self.assertEqual(new,expected,i)
  for old,new in zip(self.oldstory['nodes'],self.story['nodes']):
   if old['id']=='school-ending.00090680':
    old=copy.deepcopy(old);old['alternatives']=sorted(set(old['alternatives'])|{'school-ending.00090780'})
   self.assertEqual(new,old,old['id'])
 def test_real_fresh_school_witness_and_only_expected_late_exclusions_removed(self):
  proof=read('assets/direction/school-ending-completion-provenance.json');self.assertEqual(proof['witness_route']['initial_flags'],{'@ラップ回数':0});self.assertFalse(proof['synthetic_normal_flags']);self.assertEqual(proof['executed_original_guard'][0]['flags']['@勝平バッド'],1)
  self.assertTrue(all(s['day']==32 and s['return_stack']==[65195]for s in proof['states'].values()));missing={(r['source']['scene'],r['source']['text_id'])for r in self.old['coverage']['excluded_source_messages']}-{(r['source']['scene'],r['source']['text_id'])for r in self.score['coverage']['excluded_source_messages']};self.assertEqual(missing,{('seen0444',n)for n in[90780,90790,90800]})
  self.assertEqual(self.score['compatible_revisions'][-1],dict(fingerprint='4cfb9547a5b7d3fd',identity_through=199881,finished_cursors={}))
 def test_explicit_timeline_members_do_not_reassign_existing_common_ending_messages(self):
  from export_timeline import scene_membership
  oldmeta=json.loads(subprocess.check_output(['git','show',read('assets/story/school-ending-completion-scope.json')['previous_commit']+':assets/story/timeline-scenes.json']));meta=read('assets/story/timeline-scenes.json');oldstory=dict(nodes=[n for n in self.oldstory['nodes']if n['source']['scene']=='seen0444']);story=dict(nodes=[n for n in self.story['nodes']if n['source']['scene']=='seen0444']);oldmeta=dict(scenes=[s for s in oldmeta['scenes']if s['script']=='seen0444']);meta=dict(scenes=[s for s in meta['scenes']if s['script']=='seen0444']);before=scene_membership(oldstory,oldmeta);after=scene_membership(story,meta);self.assertEqual(before,{k:after[k]for k in before});self.assertEqual(len(after)-len(before),3)
if __name__=='__main__':unittest.main()
