"""Incremental warm morning, original close and script jump into the birth story."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after50 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after50')
class AfterWarmMorningTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after49-complete-v5.json');c.old_story=read('assets/story/opening-after49-complete-v5.json');c.score=read('assets/direction/opening-after50-complete-v5.json');c.story=read('assets/story/opening-after50-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_18_original_messages_morning_close_and_7_original_voices(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():rows[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    if m:=re.search(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(self.nodes),len(self.steps)),(18,40));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  byid={n['id']:n for n in self.nodes};self.assertTrue(all(n['background']=='BG044AH'for n in self.nodes));self.assertEqual(byid['after-story.19083700']['speaker'],'声音');self.assertEqual(byid['after-story.19083700']['voice'],'680064160');self.assertEqual(byid['after-story.19083850']['portraits'],['CGNG25E'])
  tail=self.steps[next(i for i,t in enumerate(self.steps)if t.get('node_id')=='after-story.19083870')+1:];self.assertEqual([t['kind']for t in tail],['window','wait','music_fade','prepare_scene','scene','goto','goto']);self.assertFalse(tail[0]['show']);self.assertEqual(tail[1]['duration_ms'],1000);self.assertEqual(tail[2]['duration_ms'],4000);self.assertEqual(tail[3]['resource'],'KURO');self.assertEqual(tail[4]['resource'],'CURRENT');self.assertEqual(tail[5]['next_scene'],'seen6801');self.assertEqual(tail[6]['next_scene'],'seen6800:after-morning-close');self.assertEqual(tail[5]['target'],len(self.score['steps']))
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),7);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','assign']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_previous_changing_town_close_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-changing-town':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19083690':self.assertEqual(b['next'],'after-story.19083700');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19083690':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19083690'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19083870'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertFalse(any(s['kind']=='assign'for s in self.steps));witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after50-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after50-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),6)
 def test_all_four_art_resources_reused_and_original_voice_bytes(self):
  import subprocess
  scope=read('assets/story/after50-scope.json');prior=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));manifest={r['resource']:r for r in prior};reuse=read('assets/art/after50-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(4,0,4,0))
  for r in reuse['resources_list']:
   if r['resource']=='BG011':self.assertEqual(r['output'],'assets/art/opening-v4/uphill.png')
   else:self.assertEqual((r['output'],r['sha256']),(manifest[r['resource']]['output'],manifest[r['resource']]['sha256']))
   self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
  self.assertFalse((BASE/'assets/art/after50').exists());self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
