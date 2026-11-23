"""Incremental difficult talks, exterior sunset tone and shared bakery art."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after58 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after58')
class AfterDifficultTalkTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after57-complete-v5.json');c.old_story=read('assets/story/opening-after57-complete-v5.json');c.score=read('assets/direction/opening-after58-complete-v5.json');c.story=read('assets/story/opening-after58-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_222_original_messages_396_events_92_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(222,396));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),92);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19093230','KURO'),('19093240','BG139'),('19093680','BG144AH'),('19093830','BG132'),('19093870','BG147'),('19094300','BG132'),('19094370','BG144AH'),('19094730','BG144AYH'),('19095060','BG141Y'),('19095370','BG107N'),('19095440','BG107N')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  for tid in['19093680','19093870','19094370']:self.assertEqual(byid['after-story.'+tid]['portraits'],[])
  self.assertEqual(byid['after-story.19095060']['portraits'],['CGSN15A']);self.assertEqual(byid['after-story.19095440']['portraits'],['CGAK23A']);self.assertEqual(byid['after-story.19094000']['voice'],'680109281');self.assertNotIn('680109280',voices);self.assertEqual(self.steps[-2]['node_id'],'after-story.19095440');wait=[s for s in self.steps if s['kind']=='wait'];self.assertEqual([(s['duration_ms'],s['interruptible'],s['source']['line'])for s in wait],[(2000,False,2650)])
 def test_previous_akio_recollection_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-akio-memories':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19093220':self.assertEqual(b['next'],'after-story.19093230');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19093220':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19093220'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19095440'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[7,8,0]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after58-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after58-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),50)
 def test_three_raw_backgrounds_shared_alias_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after58/provenance.json')['assets'];self.assertEqual({r['resource']for r in rows},{'BG132','BG141Y','BG147','BG107N'});self.assertEqual(len(rows),4)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertFalse(r['alpha'])
   if r.get('alias_of'):
    self.assertEqual(r['alias_of'],'BG007N1');self.assertEqual(r['output'],'assets/art/april29/BG007N1.png');self.assertTrue(r['physical_file_reused']);self.assertFalse(r['newly_generated']);proof=r['original_decoded_pixel_proof'];self.assertTrue(proof['decoded_pixels_identical']);a=Image.open(BASE/'reference/original/images/BG107N/BG107N.png').convert('RGBA');b=Image.open(BASE/'reference/original/images/BG007N1/BG007N1.png').convert('RGBA');self.assertEqual(a.tobytes(),b.tobytes());self.assertEqual(hashlib.sha256(a.tobytes()).hexdigest(),proof['decoded_rgba_sha256'])
   else:
    self.assertTrue(r['raw_generated_png_preserved']);self.assertTrue(r['newly_generated'])
    with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
    source=Path(r['generated_source'])
    if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  self.assertFalse((BASE/'assets/art/after58/BG107N.png').exists());reuse=read('assets/art/after58-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs'],reuse['new_logical_aliases']),(23,4,19,3,1));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after58-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
