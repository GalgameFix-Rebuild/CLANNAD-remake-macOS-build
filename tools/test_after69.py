"""Incremental summer invitation and first vacation plan."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after69 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after69')
class AfterSummerInvitationTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after68-complete-v5.json');c.old_story=read('assets/story/opening-after68-complete-v5.json');c.score=read('assets/direction/opening-after69-complete-v5.json');c.story=read('assets/story/opening-after69-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_112_original_messages_196_events_39_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(112,196));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),39);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg,pg in [('19104710','BG144D','CGSN12C'),('19104740','BG144D','CGSN10C'),('19104770','BG144D','CGSN11C'),('19104790','BG144D','CGSN14C'),('19104810','BG144D','CGSN15C'),('19104850','BG144D','CGSN11CH'),('19104950','BG144D','CGSN12CH'),('19104990','BG136',None),('19105030','BG136','CGSN10C'),('19105050','BG136','CGSN11C'),('19105060','BG136',None),('19105090','KURO',None),('19105100','BG147','CGSN11CH'),('19105140','BG147','CGSN21C'),('19105160','BG147',None),('19105330','BG147','CGSN12CH'),('19105360','BG147','CGSN14C'),('19105400','BG147','CGSN21C'),('19105490','BG147','CGSN12C'),('19105510','BG147','CGSN10C'),('19105550','BG147','CGSN11C'),('19105610','KURO',None),('19105630','BG144N1D',None),('19105780','BG144N1D',None),('19105820','KURO',None)]:
   self.assertEqual(byid['after-story.'+tid]['background'],bg);self.assertEqual(byid['after-story.'+tid]['portraits'],[pg]if pg else[])
  self.assertEqual(byid['after-story.19105630']['speaker'],'早苗');self.assertEqual(self.steps[-2]['node_id'],'after-story.19105820')
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM21']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000]);self.assertFalse(any(s['kind']=='filter'for s in self.steps))
 def test_previous_lost_years_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-lost-years':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19104700':self.assertEqual(b['next'],'after-story.19104710');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19104700':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19104700'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19105820'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after69-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after69-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),35)
 def test_eleven_raw_pngs_one_reuse_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after69/provenance.json')['assets'];self.assertEqual(len(rows),11);self.assertEqual({r['resource']for r in rows},{'BG136','BG144D','BG144N1D','CGSN10C','CGSN11C','CGSN12C','CGSN14C','CGSN15C','CGSN21C','CGSN11CH','CGSN12CH'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds'])
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after69-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(12,11,1,11));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after69-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
