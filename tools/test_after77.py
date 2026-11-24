"""Incremental original optional wedding and Fuko apartment visit."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after77 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after77')
class AfterWeddingAndVisitTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after76-complete-v5.json');c.old_story=read('assets/story/opening-after76-complete-v5.json');c.score=read('assets/direction/opening-after77-complete-v5.json');c.story=read('assets/story/opening-after77-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all367_source_messages_720_events_173_voices_and_original_reward(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():rows[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(367,367,720,173));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','call','return','ambient','portrait_schedule','filter']for s in self.steps));self.assertEqual(sum(s['kind']=='unsupported'for s in self.steps),2)
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM20B','BGM08B','BGM04A','BGM08C','BGM08D','BGM20B']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000]*5+[4000]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[1000,5100,4800]);self.assertEqual([(s['resource'],s['channel'])for s in self.steps if s['kind']=='sound'],[('HGET',0)]);self.assertEqual([(s['show'],s.get('resource'))for s in self.steps if s['kind']=='light_gain'],[(True,'SHGET01'),(False,None)])
  self.assertEqual([(s['variable'],s['value'])for s in self.steps if s['kind']=='assign'],[('@公子シナリオをクリアした',{'literal':1}),('@光',{'sum':[{'variable':'@光'},{'literal':1}]}),('@キャラ色',{'literal':8}),('@子育て編で風子来訪',{'literal':1}),('@キャラ色',{'literal':0})]);self.assertEqual(RANGES,{'seen6802':(5696,6719)})
 def test_previous_park_saves_keep_original_skip_and_two_terminal_boundaries(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-park-reunion':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19128660':self.assertEqual(b['alternatives'],['after-story.19128700']);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19128660':len(self.old['steps'])});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19132380'});self.assertIn('after-story.19128660',self.score['terminal_messages']);self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);self.assertEqual(self.steps[1]['left'],{'variable':'@子育て編・公子イベントを見なかった'});self.assertTrue(any(s.get('next_scene')=='seen6802:after-kouko-wedding-and-fuko-visit'for s in self.steps))
 def test_undated_timeline_genuine_routes_and_no_invented_wedding_cg(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertTrue(all(self.score['review_routes'][n['id']]['initial_flags']['@風子のために光を使った']==1 for n in self.nodes));self.assertFalse((BASE/'assets/direction/after77-conditional-fixtures.json').exists());validate_timeline(read('assets/story/timeline-after77-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),140)
  by={n['id']:n for n in self.nodes};self.assertEqual((by['after-story.19128790']['background'],by['after-story.19128790']['portraits']),('BG015',['CGKO11B']));self.assertEqual(by['after-story.19128880']['portraits'],['CGUS19C']);self.assertEqual(by['after-story.19132080']['background'],'BG041Y');self.assertFalse(any(n['background'].startswith('FG')for n in self.nodes))
 def test_ten_raw_pngs_eighteen_reuses_and_new_voice_bytes_only(self):
  from PIL import Image
  art=read('assets/art/after77/provenance.json');rows=art['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(10,8));self.assertFalse(art['character_rule_scope'][0]['fixed_old_redraw_template']);reuse=read('assets/art/after77-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(28,10,18,10));scope=read('assets/story/after77-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  for a,b in [('BG044B','BG144B'),('BG044BN1','BG144BN1')]:
   with Image.open(BASE/f'reference/original/images/{a}/{a}.png')as x,Image.open(BASE/f'reference/original/images/{b}/{b}.png')as y:self.assertNotEqual(x.convert('RGBA').tobytes(),y.convert('RGBA').tobytes())
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
