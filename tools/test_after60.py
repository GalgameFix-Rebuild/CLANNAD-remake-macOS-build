"""Incremental autumn home visit, family support, sunset and winter street."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after60 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after60')
class AfterWarmVigilTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after59-complete-v5.json');c.old_story=read('assets/story/opening-after59-complete-v5.json');c.score=read('assets/direction/opening-after60-complete-v5.json');c.story=read('assets/story/opening-after60-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_91_original_messages_172_events_38_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(91,172));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),38);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19097510','BG080'),('19097520','BG044AH'),('19097660','BG044AH'),('19097860','BG044AH'),('19098150','BG041Y'),('19098370','BG249'),('19098410','BG249')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  for tid in ['19097550','19097660','19097760','19097810','19097980','19098370','19098410']:self.assertEqual(byid['after-story.'+tid]['portraits'],[])
  self.assertEqual(byid['after-story.19097660']['speaker'],'医师');self.assertEqual(byid['after-story.19097660']['voice'],'680112000');self.assertNotIn('680112500',voices);self.assertIsNone(byid['after-story.19097980'].get('voice'));self.assertEqual(self.steps[-3]['node_id'],'after-story.19098410');self.assertEqual(self.steps[-2]['value']['literal'],0)
  self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000]);self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM24']);self.assertFalse(any(s['kind']=='filter'for s in self.steps))
 def test_previous_family_dreams_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-family-dreams':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19097500':self.assertEqual(b['next'],'after-story.19097510');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19097500':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19097500'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19098410'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[8,0]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after60-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after60-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),31)
 def test_one_raw_winter_street_13_reuses_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after60/provenance.json')['assets'];self.assertEqual(len(rows),1);r=rows[0];self.assertEqual(r['resource'],'BG249');p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved']);self.assertFalse(r['alpha'])
  with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  source=Path(r['generated_source'])
  if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after60-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(14,1,13,1));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after60-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
