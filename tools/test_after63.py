"""Incremental late-January fever, Akio search and ordinary future."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after63 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after63')
class AfterOrdinaryFutureTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after62-complete-v5.json');c.old_story=read('assets/story/opening-after62-complete-v5.json');c.score=read('assets/direction/opening-after63-complete-v5.json');c.story=read('assets/story/opening-after63-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_127_original_messages_189_events_36_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(127,189));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),36);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19100470','KURO'),('19100690','KURO'),('19100700','BG244B'),('19100710','BG244B'),('19100920','BG239'),('19100990','BG239'),('19101050','KURO'),('19101060','BG033'),('19101240','BG033'),('19101320','BG244BN1'),('19101730','BG244BN1')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  for tid in ['19100710','19100990','19101050','19101240','19101320','19101390','19101730']:self.assertEqual(byid['after-story.'+tid]['portraits'],[])
  self.assertEqual(byid['after-story.19100710']['speaker'],'早苗');self.assertEqual(byid['after-story.19100990']['speaker'],'声音');self.assertNotIn('680114720',voices);self.assertIsNone(byid['after-story.19101130'].get('voice'));self.assertIsNone(byid['after-story.19101240'].get('voice'));self.assertEqual(self.steps[-2]['node_id'],'after-story.19101730')
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM18B']);self.assertFalse(any(s['kind']in ['filter','music_fade']for s in self.steps))
 def test_previous_new_year_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-new-year-song':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19100460':self.assertEqual(b['next'],'after-story.19100470');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19100460':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19100460'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19101730'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after63-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after63-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),31)
 def test_three_raw_sprites_7_reuses_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after63/provenance.json')['assets'];self.assertEqual(len(rows),3);self.assertEqual({r['resource']for r in rows},{'CGAK12C','CGAK19C','CGAK20C'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,4/3 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds'])
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after63-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(10,3,7,3));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after63-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
