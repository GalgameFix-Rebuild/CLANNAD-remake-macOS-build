"""After Story April14 source coverage, real inheritance and phase-specific date."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after09 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after09')
class AfterApril14Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after08-complete-v5.json');c.old_story=read('assets/story/opening-after08-complete-v5.json');c.score=read('assets/direction/opening-after09-complete-v5.json');c.story=read('assets/story/opening-after09-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_30_original_messages_and_67_events(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if m:expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual(len(self.nodes),30);self.assertEqual(len(self.steps),67);self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_only_the_opening_production_boundary_continues(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0414':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19004320':self.assertEqual(b['next'],'after-story.19004340')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19004320':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19004320'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19004630'})
 def test_wednesday_navigation_has_no_invented_calendar(self):
  from export_timeline import validate_timeline
  self.assertIsNone(self.score['chapter_sections'][CHAPTER_KEY]['calendar'])
  self.assertFalse(any(s['kind']=='calendar_start' for s in self.steps))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after09-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),4)
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==37 and e['detail']=='After Story · 4月14日'];self.assertEqual(len(entries),4);self.assertTrue(all('calendar' not in e for e in entries));self.assertEqual({a['entry_message'] for a in added},{e['node_id'] for e in entries})
 def test_six_art_resources_reused_and_13_original_voices(self):
  import subprocess
  old=json.loads(subprocess.check_output(['git','show',read('assets/story/after09-scope.json')['previous_git_commit']+':assets/art/chapter-provenance.json']))
  manifest={r['resource']:r for r in old}
  resources={'BG001Y','BG004AN1','CGNG10A','CGNG18','CGNG32A','CGNG34A'}
  for id in resources:
   r=manifest[id];self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
  self.assertFalse((BASE/'assets/art/after09').exists())
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'}-prior;self.assertEqual(voices,{str(i) for i in range(680003680,680003921,20)});audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
