"""Incremental Naoyuki reconciliation and farewell."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after74 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after74')
class AfterNaoyukiFarewellTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after73-complete-v5.json');c.old_story=read('assets/story/opening-after73-complete-v5.json');c.score=read('assets/direction/opening-after74-complete-v5.json');c.story=read('assets/story/opening-after74-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_204_original_messages_337_events_52_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(204,337));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),52);self.assertFalse(any(s['kind']in['choice','call','return','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg,pg in [('19120640','BG102',None),('19120820','BG107','CGSN14C'),('19121070','BG108',None),('19121160','BG110',None),('19121210','BG110','CGNY12'),('19121850','BG110','CGNY12'),('19121860','KURO',None),('19121920','BG008A',None),('19121950','BG008A','CGNY12A'),('19122020','BG008A','CGNY10A'),('19122080','SIRO',None),('19122170','BG008A','CGUS10'),('19122210','FGSB11A',None),('19122460','FGSB11B',None),('19122610','FGSB11A',None),('19122680','BG008A',None)]:
   self.assertEqual(byid['after-story.'+tid]['background'],bg);self.assertEqual(byid['after-story.'+tid]['portraits'],[pg]if pg else[])
  self.assertNotIn('680210000',voices);self.assertIn('680209970',voices);self.assertIsNone(byid['after-story.19122170'].get('voice'));self.assertEqual(self.steps[-1]['next_scene'],'seen6802:after-naoyuki-farewell')
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM08D','BGM01','BGM25B']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,3000]);self.assertFalse(any(s['kind']=='filter'for s in self.steps))
  schedule=next(s for s in self.steps if s['kind']=='portrait_schedule');self.assertEqual((schedule['resource'],schedule['delay_ms'],schedule['duration_ms']),('CGNY10',2114,300));self.assertEqual(schedule['macro_source'],{'file':'_system_adv.inc','line':666})
  branches=[s for s in self.steps if s['kind']=='branch'];self.assertEqual(len(branches),1);self.assertEqual((branches[0]['left'],branches[0]['op'],branches[0]['right']),({'variable':'@直幸シナリオをクリアした'},'==',{'literal':0}))
  self.assertEqual([(s['show'],s.get('resource'))for s in self.steps if s['kind']=='light_gain'],[(True,'SHGET01'),(False,None)]);self.assertEqual([(s['resource'],s['channel'])for s in self.steps if s['kind']=='sound'],[('HGET',0)]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'and s['source']['line']==4032],[5100,4800]);self.assertEqual(self.steps[-3]['resource'],'SIRO')
  meta=[s for s in self.steps if s['kind']=='unsupported'];self.assertEqual(len(meta),3);self.assertTrue(all(s['classification']=='nonvisual_metadata'for s in meta));self.assertEqual(sum(s['command']=='@WINDOW_CLOSE_OFF'for s in meta),2);self.assertTrue(any(s['command'].startswith('@SET_TITLE(')for s in meta))
 def test_previous_family_night_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-return-home':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19120630':self.assertEqual(b['next'],'after-story.19120640');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19120630':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19120630'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19122680'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([(s['variable'],s['value'])for s in self.steps if s['kind']=='assign'],[('@直幸シナリオをクリアした',{'literal':1}),('@光',{'sum':[{'variable':'@光'},{'literal':1}]})]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after74-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after74-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),49)
 def test_six_raw_pngs_one_identical_source_alias_ten_reuses_and_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after74/provenance.json')['assets'];self.assertEqual(len(rows),7);self.assertEqual({r['resource']for r in rows},{'BG008A','BG108','BG110','CGNY10A','CGNY12A','FGSB11A','FGSB11B'});scope=read('assets/story/after74-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256'])
   if r.get('physical_alias_of'):
    self.assertEqual(r['physical_alias_of'],'BG010');self.assertEqual((r['output'],r['sha256']),(catalog['BG010']['output'],catalog['BG010']['sha256']));self.assertFalse(r['new_physical_png']);self.assertFalse((BASE/'assets/art/after74/BG110.png').exists())
    with Image.open(BASE/r['reference'])as x,Image.open(BASE/catalog['BG010']['reference'])as y:self.assertEqual(x.convert('RGBA').tobytes(),y.convert('RGBA').tobytes())
    continue
   self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_bottom'],720)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after74-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs'],reuse['physical_aliases']),(17,7,10,6,1));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  self.assertIn('CGNY10',{r['resource']for r in reuse['resources_list']});self.assertIn('SHGET01',{r['resource']for r in reuse['resources_list']})
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
