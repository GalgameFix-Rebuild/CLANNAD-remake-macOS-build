"""Incremental original Kouko/Fuko reunion and common father-daughter park."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after76 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after76')
class AfterParkReunionTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after75-complete-v5.json');c.old_story=read('assets/story/opening-after75-complete-v5.json');c.score=read('assets/direction/opening-after76-complete-v5.json');c.story=read('assets/story/opening-after76-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_426_nodes_871_events_194_voices_choice_and_both_parallel_source_lines(self):
  from compile_chapters import tokens,message_id
  text_rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text_rows[int(row[-1])]=row
  expected={};parallel={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    for m in re.finditer(r'@mes_par[01]\(\s*(\d+)',text):parallel[message_id(scene,int(m[1]))]=(line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(expected),len(parallel),len(self.nodes),len(self.steps)),(425,2,426,871));by={n['id']:n for n in self.nodes};self.assertEqual(set(by),set(expected)|{'after-story.19128310'})
  for id,(line,tid)in expected.items():self.assertEqual(by[id]['source']['line'],line);self.assertEqual(by[id]['text'],text_rows[tid][3]or text_rows[tid][2])
  pair=by['after-story.19128310'];self.assertEqual(pair['speaker'],'朋也 / 早苗');self.assertEqual({n['id']for n in pair['parallel']},set(parallel));self.assertEqual(pair['text'],'\u3000\u3000'.join(n['text']for n in pair['parallel']))
  for n in pair['parallel']:
   line,tid=parallel[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],text_rows[tid][3]or text_rows[tid][2])
  self.assertEqual(pair['voice'],'680214660');self.assertEqual(sum(s['kind']=='voice'and s['clip_id']=='680214660'for s in self.steps),1);self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),194)
  choice=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(choice),1);self.assertEqual([(o['text_id'],o['text'])for o in choice[0]['options']],[(19124430,'去看看'),(19124440,'在这里等')]);self.assertEqual(choice[0]['source'],{'file':'seen6802.ss','line':4468})
  self.assertFalse(any(s['kind']in['call','return','filter','ambient','portrait_schedule']for s in self.steps));self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM14','BGM08D','BGM15']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[2500,2500,3000,3000]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[5100,4800]);self.assertEqual([(s['resource'],s['channel'])for s in self.steps if s['kind']=='sound'],[('HGET',0)]);self.assertEqual([(s['show'],s.get('resource'))for s in self.steps if s['kind']=='light_gain'],[(True,'SHGET01'),(False,None)])
  timed=[s for s in self.steps if s['kind']=='scene'and s['source']['line']==4492];self.assertEqual([(s['resource'],s['duration_ms'],s['close_window'])for s in timed],[('KURO',1000,True),('CURRENT',1000,False)])
  address=[s for s in self.steps if s['kind']=='assign'and s['variable']=='@呼称＿朋也→公子＿伊吹先生'];self.assertEqual([(s['value'],s['source']['line'],s['macro_source']['line'])for s in address],[({'literal':1},4580,376),({'literal':0},5024,375)]);self.assertTrue(any('《＄呼称＿朋也→公子》'in n['text']for n in self.nodes));self.assertEqual(sum(s['kind']=='unsupported'for s in self.steps),2)
  for id,bg,pg in [(19124190,'BG007',None),(19124410,'BG007','CGAK13E'),(19124850,'BG038','CGKO10'),(19126900,'BG038','CGKO19'),(19126930,'BG038','CGKO12'),(19128310,'BG038','CGSN12'),(19128400,'BG038',None),(19128440,'BG038',None),(19128460,'BG038',None),(19128660,'BG038',None)]:
   n=by['after-story.'+str(id)];self.assertEqual(n['background'],bg);self.assertEqual(n['portraits'],[pg]if pg else[])
  self.assertTrue(any(s.get('next_scene')=='seen6802:after-park-reunion'for s in self.steps));self.assertEqual(RANGES,{'seen6802':(4370,5695)})
 def test_previous_summer_and_callee_saves_remain_compatible_with_original_skip_edge(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-new-father-daughter-life':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19124160':self.assertEqual(b['alternatives'],['after-story.19124190','after-story.19128460']);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19124160':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19124160'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19128660'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'][:len(self.old['menu_entries'])],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);self.assertEqual(len(self.score['menu_entries'])-len(self.old['menu_entries']),1)
 def test_genuine_routes_preferred_isolated_zero_adds_no_messages_and_undated_timeline(self):
  profiles=read('assets/direction/after44-review-profiles.json');self.assertEqual(len(profiles),11);self.assertTrue(all(p['flags']['@風子のために光を使った']==1 for p in profiles));witness=read('assets/direction/after44-prefix-witnesses.json');self.assertEqual(len(witness['witnesses']),34);self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted'])
  cases=read('assets/direction/after76-conditional-fixtures.json')['fixtures'];self.assertEqual(len(cases),1);self.assertTrue(cases[0]['synthetic']);self.assertFalse(cases[0]['normal_progress_granted']);self.assertEqual(cases[0]['overrides'],{'@風子のために光を使った':0});self.assertEqual(cases[0]['expected_exclusive_messages'],[])
  coverage=self.score['coverage']['after76_incremental'];self.assertEqual((coverage['genuine_profiles'],coverage['synthetic_predicate_fixtures']),(11,1));self.assertTrue(coverage['genuine_routes_preferred']);self.assertEqual(coverage['isolated_skip_exclusive_messages'],0);self.assertTrue(all(self.score['review_routes'][n['id']]['initial_flags']['@風子のために光を使った']==1 for n in self.nodes));self.assertFalse((BASE/'assets/direction/after76-prefix-witnesses.json').exists())
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps))
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after76-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),205)
 def test_14_raw_portraits_25_direct_reuses_and_original_voice_bytes(self):
  from PIL import Image
  art=read('assets/art/after76/provenance.json');rows=art['assets'];self.assertEqual(len(rows),14);self.assertTrue(all(r['alpha']for r in rows));self.assertEqual(sum(r['resource'].startswith('CGFU')for r in rows),10);self.assertFalse(art['character_rule_scope'][0]['fixed_old_redraw_template']);scope=read('assets/story/after76-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,3/4,delta=.03);self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after76-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(39,14,25,14));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
