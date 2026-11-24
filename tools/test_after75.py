"""Incremental father-daughter life and both complete kindergarten branches."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after75 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after75')
class AfterNewFamilyLifeTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after74-complete-v5.json');c.old_story=read('assets/story/opening-after74-complete-v5.json');c.score=read('assets/direction/opening-after75-complete-v5.json');c.story=read('assets/story/opening-after75-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_254_original_messages_434_events_73_voices_and_complete_called_story(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(254,434));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),73)
  self.assertEqual(sum(n['source']['scene']=='seen3001'for n in self.nodes),111);self.assertEqual(sum(n['id'].startswith('kyou-after.')for n in self.nodes),111)
  self.assertFalse(any(s['kind']in['choice','assign','filter','sound','ambient','light_gain','portrait_schedule']for s in self.steps))
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM17A']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,4000]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[1000])
  meta=[s for s in self.steps if s['kind']=='unsupported'];self.assertEqual(len(meta),1);self.assertEqual(meta[0]['classification'],'nonvisual_metadata');self.assertTrue(meta[0]['command'].startswith('@SET_TITLE('))
  calls=[s for s in self.steps if s['kind']=='call'];returns=[s for s in self.steps if s['kind']=='return'];self.assertEqual((len(calls),len(returns)),(1,1));self.assertEqual(calls[0]['source'],{'file':'seen6802.ss','line':4298});self.assertEqual(returns[0]['source'],{'file':'seen3001.ss','line':313})
  self.assertEqual([(s['left'],s['op'],s['right'])for s in self.steps if s['kind']=='branch'],[({'variable':'@藤林姉妹と渚知り合った'},'==',{'literal':1}),({'variable':'@藤林姉妹と渚知り合った'},'==',{'literal':0})])
  by={n['id']:n for n in self.nodes}
  for id,bg,pg in [('after-story.19122710','KURO',None),('after-story.19122850','BG144B','CGUS21C'),('after-story.19122950','BG133B',None),('after-story.19123170','BG049','CGYS10H'),('after-story.19123480','BG144BY',None),('after-story.19123510','BG144BN1','CGUS10'),('after-story.19123590','BG144AN2',None),('after-story.19123730','BG090',None),('after-story.19123810','BG133B',None),('after-story.19124160','BG180',None),('kyou-after.02000100','BG133B','CGBT20'),('kyou-after.02000520','BG133B','CGKY12I')]:
   self.assertEqual(by[id]['background'],bg);self.assertEqual(by[id]['portraits'],[pg]if pg else[])
  self.assertTrue(any(s.get('next_scene')=='seen6802:after-new-father-daughter-life'for s in self.steps));self.assertEqual(max(n['source']['line']for n in self.nodes if n['source']['scene']=='seen3001'),311)
 def test_previous_farewell_continues_and_historical_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-naoyuki-farewell':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19122680':self.assertEqual(b['next'],'after-story.19122710');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19122680':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19122680'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19124160'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_genuine_prefixes_separate_unmet_predicate_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34)
  profiles=read('assets/direction/after44-review-profiles.json');self.assertEqual(len(profiles),11);self.assertTrue(all(p['flags']['@@藤林姉妹と渚知り合った']==1 for p in profiles));fixture=read('assets/direction/after75-conditional-fixtures.json')['fixtures'];self.assertEqual(len(fixture),1);self.assertTrue(fixture[0]['synthetic']);self.assertFalse(fixture[0]['normal_progress_granted']);self.assertEqual(fixture[0]['overrides'],{'@@藤林姉妹と渚知り合った':0});self.assertEqual(len(fixture[0]['expected_exclusive_messages']),35)
  coverage=self.score['coverage']['after75_incremental'];self.assertEqual((coverage['genuine_profiles'],coverage['synthetic_predicate_fixtures']),(11,1));self.assertFalse((BASE/'assets/direction/after75-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after75-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),82)
 def test_24_raw_pngs_ten_direct_reuses_and_original_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after75/provenance.json')['assets'];self.assertEqual(len(rows),24);self.assertEqual(sum(r['alpha']for r in rows),20);scope=read('assets/story/after75-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4 if r['alpha']else 16/9,delta=.03)
    if r['alpha']:
     self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after75-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(34,24,10,24));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
