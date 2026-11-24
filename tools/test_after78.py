"""Incremental original sports-day invitation and both teacher branches."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after78 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after78')
class AfterSportsDayPromiseTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after77-complete-v5.json');c.old_story=read('assets/story/opening-after77-complete-v5.json');c.score=read('assets/direction/opening-after78-complete-v5.json');c.story=read('assets/story/opening-after78-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all223_source_messages_423_events_91_voices_and_bounded_kyou_call(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',t):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(223,223,423,91));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],{'scene':scene,'line':line,'text_id':tid});self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','unsupported','wait','ambient','filter','light_gain','sound','assign','portrait_schedule']for s in self.steps));self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM14','BGM08C','BGM08A']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000,3000])
  calls=[s for s in self.steps if s['kind']=='call'];returns=[s for s in self.steps if s['kind']=='return'];self.assertEqual((len(calls),len(returns)),(1,1));self.assertEqual(calls[0]['source'],{'file':'seen6802.ss','line':6731});self.assertEqual(self.score['steps'][calls[0]['target']]['node_id'],'kyou-after.02001130');self.assertEqual(returns[0]['source'],{'file':'seen3001.ss','line':566});self.assertEqual(sum(n['id'].startswith('kyou-after.')for n in self.nodes),87);self.assertEqual(RANGES,{'seen6802':(6720,7118),'seen3001':(329,566)})
 def test_both_previous_optional_endings_resume_and_old_wedding_live_edge_remains(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-kouko-wedding-and-fuko-visit':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']in['after-story.19128660','after-story.19132380']:
    expected=['after-story.19132420','kyou-after.02001130']
    if a['id']=='after-story.19128660':expected.insert(0,'after-story.19128700')
    self.assertEqual(b['alternatives'],expected);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps'])for id in ['after-story.19128660','after-story.19132380']});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19128660','after-story.19132380'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19133770'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_real_kyou183_isolated_teacher40_and_undated99_timeline_anchors(self):
  from export_timeline import validate_timeline
  profiles=read('assets/direction/after44-review-profiles.json');self.assertEqual(len(profiles),11);self.assertTrue(all(p['flags']['@@藤林姉妹と渚知り合った']==1 for p in profiles));case=read('assets/direction/after78-conditional-fixtures.json')['fixtures'][0];self.assertTrue(case['synthetic']);self.assertFalse(case['normal_progress_granted']);self.assertEqual(case['overrides'],{'@@藤林姉妹と渚知り合った':0});exclusive=set(case['expected_exclusive_messages']);self.assertEqual(len(exclusive),40);self.assertEqual(len(self.nodes)-len(exclusive),183)
  for n in self.nodes:self.assertEqual(self.score['review_routes'][n['id']]['initial_flags']['@@藤林姉妹と渚知り合った'],0 if n['id']in exclusive else 1)
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['first_message'],'kyou-after.02001130');self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));validate_timeline(read('assets/story/timeline-after78-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),99)
  by={n['id']:n for n in self.nodes};self.assertEqual(by['after-story.19132820']['background'],'KURO');self.assertEqual((by['after-story.19133770']['background'],by['after-story.19133770']['portraits']),('BG049',[]));self.assertTrue(any(s.get('next_scene')=='seen6802:after-sports-day-promise'for s in self.steps))
 def test_ten_raw_pngs_23_direct_reuses_and_new_voice_bytes(self):
  from PIL import Image
  art=read('assets/art/after78/provenance.json');rows=art['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(10,9));reuse=read('assets/art/after78-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(33,10,23,10));scope=read('assets/story/after78-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  with Image.open(BASE/'reference/original/images/BG033B/BG033B.png')as x,Image.open(BASE/'reference/original/images/BG133B/BG133B.png')as y:self.assertNotEqual(x.convert('RGBA').tobytes(),y.convert('RGBA').tobytes())
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
