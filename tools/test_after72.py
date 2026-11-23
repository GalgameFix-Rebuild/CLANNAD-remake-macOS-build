"""Incremental flower-field reunion."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after72 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after72')
class AfterFlowerFieldReunionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after71-complete-v5.json');c.old_story=read('assets/story/opening-after71-complete-v5.json');c.score=read('assets/direction/opening-after72-complete-v5.json');c.story=read('assets/story/opening-after72-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_449_original_messages_701_events_144_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(449,701));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),144);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg,pg in [('19113190','BG180',None),('19113260','BG061','CGUS10HR'),('19113270','BG061',None),('19113480','BG061','CGUS23HR'),('19113830','BG061','CGUS14HR'),('19113930','BG061A',None),('19114030','BG062',None),('19114420','BG063','CGUS25HR'),('19114630','BG063',None),('19115110','BG063Y',None),('19115120','BG063Y','CGUS23HR'),('19115640','BG064Y',None),('19115670','BG064Y','CGSI10'),('19115840','BG065Y',None),('19116710','BG064Y','CGSI10'),('19116850','BG063Y',None),('19116880','BG063Y','CGUS23HR'),('19117310','BG063Y','CGUS15HR'),('19117520','FGSB20',None),('19117580','KURO',None),('19117590','BG062',None),('19117670','BG062',None)]:
   self.assertEqual(byid['after-story.'+tid]['background'],bg);self.assertEqual(byid['after-story.'+tid]['portraits'],[pg]if pg else[])
  self.assertEqual(self.steps[-2]['node_id'],'after-story.19117670')
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM23','BGM01','BGM23','BGM08D','BGM25B','BGM25A']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,1500,3000,3000,2500,4000,4000]);self.assertFalse(any(s['kind']=='filter'for s in self.steps))
  self.assertEqual([(s['resource'],s['duration_ms'])for s in self.steps if s['source']['line']==2229],[('KURO',1000),('CURRENT',1000)])
  look=next(s for s in self.steps if s['source']['line']==1967);self.assertEqual((look['kind'],look['portraits'],look['effect_id'],look['engine_wipe_id'],look['duration_ms']),('scene',[],20,1,0));reveal=next(s for s in self.steps if s['source']['line']==2788);self.assertEqual((reveal['portraits'],reveal['effect_id'],reveal['duration_ms']),([],4,2000))
  self.assertEqual([(s['resource'],s['channel'],s['fade_ms'])for s in self.steps if s['kind']=='ambient'],[('NAMI',0,0)]);self.assertEqual([(s['channel'],s['duration_ms'])for s in self.steps if s['kind']=='ambient_fade'],[(0,3000)])
 def test_previous_first_travel_day_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-first-travel-day':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19113180':self.assertEqual(b['next'],'after-story.19113190');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19113180':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19113180'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19117670'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[('@キャラ色',3),('@キャラ色',3),('@キャラ色',3),('@キャラ色',0)]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after72-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after72-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),84)
 def test_eleven_raw_pngs_six_reuses_and_original_new_voice_bytes(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after72/provenance.json')['assets'];self.assertEqual(len(rows),11);self.assertEqual({r['resource']for r in rows},{'BG061A','BG062','BG063','BG063Y','BG064Y','BG065Y','CGSI10','CGUS14HR','CGUS23HR','CGUS25HR','FGSB20'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds'])
   if r['alpha']and r['resource'].startswith('CGUS'):self.assertGreater(r['screen_top'],250);self.assertLess(r['screen_bottom']-r['screen_top'],500)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after72-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(17,11,6,11));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  scope=read('assets/story/after72-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  track=next(t for t in read('assets/audio/music-loops.json')['tracks']if t['resource']=='BGM25A');self.assertEqual((track['frame_count'],track['loop_frame'],track['sample_rate'],track['channels']),(10890818,8873,44100,2));self.assertEqual(hashlib.sha256((BASE/track['asset']).read_bytes()).hexdigest(),track['asset_sha256'])
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
