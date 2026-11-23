"""Incremental first father-daughter travel day."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after71 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after71')
class AfterFirstTravelDayTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after70-complete-v5.json');c.old_story=read('assets/story/opening-after70-complete-v5.json');c.score=read('assets/direction/opening-after71-complete-v5.json');c.story=read('assets/story/opening-after71-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_365_original_messages_557_events_85_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(365,557));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),85);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg,pg in [('19109540','BG101A',None),('19109640','BG101A','CGUS21'),('19109720','BG101A',None),('19109760','BG101A','CGUS13'),('19110130','BG102','CGUS10HR'),('19110230','BG101A','CGUS18HR'),('19110260','BG033',None),('19110490','BG033','CGUS19HR'),('19110510','BG136',None),('19110540','BG061',None),('19110620','KURO',None),('19110670','BG061','CGUS13HR'),('19110840','BG061',None),('19110910','BG061','CGUS12HR'),('19111270','BG061',None),('19111480','BG061',None),('19111960','KURO',None),('19111980','BG061',None),('19111990','BG061','CGUS19HR'),('19112020','BG061',None),('19112270','BG061','CGUS15HR'),('19112400','KURO',None),('19112550','BG184',None),('19112760','BG184',None),('19112990','BG184',None),('19113000','KURO',None),('19113020','BG085',None),('19113180','KURO',None)]:
   self.assertEqual(byid['after-story.'+tid]['background'],bg);self.assertEqual(byid['after-story.'+tid]['portraits'],[pg]if pg else[])
  self.assertNotIn('680202240',voices);self.assertIsNone(byid['after-story.19109980'].get('voice'));self.assertEqual(self.steps[-2]['node_id'],'after-story.19113180')
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM15','BGM17A','BGM23','BGM08D','BGM08A','BGM25B','BGM08D']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,2500,3000,2000,3000,4000,3000]);self.assertFalse(any(s['kind']=='filter'for s in self.steps))
  for line,duration in [(1212,1000),(1241,1000),(1567,1500),(1607,1500)]:self.assertEqual([(s['resource'],s['duration_ms'])for s in self.steps if s['source']['line']==line],[('KURO',duration),('CURRENT',duration)])
 def test_previous_first_day_alone_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-first-day-with-ushio':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19109530':self.assertEqual(b['next'],'after-story.19109540');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19109530':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19109530'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19113180'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after71-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after71-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),62)
 def test_five_raw_pngs_fourteen_reuses_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after71/provenance.json')['assets'];self.assertEqual(len(rows),5);self.assertEqual({r['resource']for r in rows},{'BG061','CGUS13','CGUS13HR','CGUS18HR','CGUS21'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds'])
   if r['alpha']:self.assertGreater(r['screen_top'],250);self.assertLess(r['screen_bottom']-r['screen_top'],500)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after71-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(19,5,14,5));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after71-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  track=next(t for t in read('assets/audio/music-loops.json')['tracks']if t['resource']=='BGM23');self.assertEqual((track['frame_count'],track['loop_frame'],track['sample_rate'],track['channels']),(6781979,2115752,44100,2));self.assertEqual(hashlib.sha256((BASE/track['asset']).read_bytes()).hexdigest(),track['asset_sha256'])
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
