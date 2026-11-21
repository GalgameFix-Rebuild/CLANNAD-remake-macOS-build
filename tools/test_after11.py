"""Work introduction source coverage, authentic inherited contexts and new media."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after11 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after11')
class AfterWorkIntroductionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after10-complete-v5.json');c.old_story=read('assets/story/opening-after10-complete-v5.json');c.score=read('assets/direction/opening-after11-complete-v5.json');c.story=read('assets/story/opening-after11-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_411_original_messages_and_744_events(self):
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
  self.assertEqual(len(self.nodes),411);self.assertEqual(len(self.steps),744);self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_only_the_opening_production_boundary_continues(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:work-introduction':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19004880':self.assertEqual(b['next'],'after-story.19004900')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19004880':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19004880'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19009060'})
 def test_new_navigation_and_conditional_anchors_remain_undated(self):
  from export_timeline import validate_timeline
  self.assertIsNone(self.score['chapter_sections'][CHAPTER_KEY]['calendar'])
  self.assertFalse(any(s['kind']=='calendar_start' for s in self.steps))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after11-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),21)
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==37 and e['detail']=='After Story · 开始工作的契机'];self.assertEqual(len(entries),21);self.assertTrue(all('calendar' not in e for e in entries));self.assertEqual({a['entry_message'] for a in added},{e['node_id'] for e in entries})
  art=read('assets/story/art-review-checkpoints.json');self.assertTrue({'BG038','BG044Z'}<={e['resource'] for e in art})
 def test_two_raw_backgrounds_and_142_original_voices_only(self):
  import subprocess
  scope=read('assets/story/after11-scope.json');prior=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));old={r['resource']:r for r in prior};new=read('assets/art/after11/provenance.json')['assets'];self.assertEqual({r['resource'] for r in new},{'BG038','BG044Z'})
  current={r['resource']:r for r in read('assets/art/chapter-provenance.json')}
  for row in new:
   self.assertEqual(current[row['resource']],row);self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256']);self.assertEqual(Path(row['generated_source']).resolve(),(BASE/row['output']).resolve())
   from PIL import Image
   with Image.open(BASE/row['output']) as im:
    self.assertEqual(im.size,(1672,941));self.assertIn(im.mode,('RGB','RGBA'))
    if 'A' in im.getbands():self.assertEqual(im.getchannel('A').getextrema(),(255,255))
  resources={r for n in self.nodes for r in [n['background'],*n['portraits']] if r!='KURO'};self.assertEqual(len(resources),42);self.assertEqual(len(resources-old.keys()),2)
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  prior_voices={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'}-prior_voices;self.assertEqual(len(voices),142);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
 def test_seven_genuine_profiles_cover_all_four_yoshino_contexts(self):
  from after_story_profiles import permanent_names
  profiles=read('assets/direction/after11-review-profiles.json');proof=read('assets/direction/after11-profile-witnesses.json');self.assertEqual(len(profiles),7);self.assertEqual(profiles[:4],read('assets/direction/after02-review-profiles.json'))
  permitted=set(permanent_names());contexts=set()
  for p in profiles:
   self.assertTrue(set(p['flags'])<=permitted)
   contexts.add(tuple(p['flags'].get(k,0) for k in ['@@芳野に学生編で出会った','@@バスケメンバー芳野に決定','@@芳野と会ったが手伝わずに去った']))
  self.assertEqual(contexts,{(0,0,0),(0,0,1),(1,0,0),(1,1,0)})
  self.assertEqual(len(proof['additional_profiles']),3)
  for profile,row in zip(profiles[4:],proof['additional_profiles']):self.assertEqual(profile['flags'],row['flags']);self.assertEqual(row['actual_ending'],'chapter31.nagisa.18149930');self.assertTrue(row['choices'])
if __name__=='__main__':unittest.main()
