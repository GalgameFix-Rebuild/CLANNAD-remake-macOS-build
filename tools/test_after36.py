"""Incremental original summer dialogue, CD caller, inherited saves and new media."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after36 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after36')
class AfterSummerOpportunityTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after35-complete-v5.json');c.old_story=read('assets/story/opening-after35-complete-v5.json');c.score=read('assets/direction/opening-after36-complete-v5.json');c.story=read('assets/story/opening-after36-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_488_original_nodes_489_speech_parts_945_events_and_three_nested_menus(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes(?:_par[01])?\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps),len(expected)),(488,945,489));actual={}
  for n in self.nodes:
   parts=n.get('parallel',[n]);self.assertEqual(n['text'],'　　'.join(rows[p['source']['text_id']][3]or rows[p['source']['text_id']][2]for p in parts))
   for p in parts:actual[p['id']]=(p['source']['line'],p['source']['text_id'])
  self.assertEqual(actual,expected);self.assertEqual(len([n for n in self.nodes if n.get('parallel')]),1)
  menus=[s for s in self.steps if s['kind']=='choice'];self.assertEqual([[o['text_id']for o in s['options']]for s in menus],[[19047650,19047660],[19047920,19047930],[19048130,19048140]])
  for menu in menus:
   for o in menu['options']:self.assertEqual(o['text'],rows[o['text_id']][3]or rows[o['text_id']][2])
  self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_old_prefix_three_finished_boundaries_and_cd_call_return_remain_correct(self):
  boundaries={'after-story.19041570','after-story.19044370','after-story.19045490'}
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-father-visit':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']in boundaries:self.assertEqual(b['next'],'after-story.19045500');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps'])for id in boundaries});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries)
  self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19047720','after-story.19048670','after-story.19049250','yoshino.14017810'})
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'][:-3],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);calls=[s for s in self.steps if s['kind']=='call'];self.assertEqual(len(calls),1);self.assertEqual((calls[0]['scene_file'],calls[0]['entry']),('seen7100',3));self.assertEqual(len([s for s in self.steps if s['kind']=='return']),1)
  self.assertEqual(len([s for s in self.steps if s.get('next_scene')=='seen6800:after-summer-opportunity']),1)
 def test_undated_navigation_original_conditions_tones_light_and_pcm(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'and s['variable']=='@キャラ色'],[3,3,4,0]);self.assertEqual({s['resource']for s in self.steps if s['kind']=='ambient'},{'HIGURASHI','ABURA'})
  reads={v['variable']for s in self.steps for v in s.values()if isinstance(v,dict)and'variable'in v};self.assertEqual(reads,{'@選択','@バスケメンバー芳野に決定','@早苗に慰めてもらった','@芳野シナリオをクリアした','@芳野ＣＤを作り始めた'})
  gain=next(s for s in self.steps if s['kind']=='assign'and s['variable']=='@光');self.assertEqual(gain['value'],{'sum':[{'variable':'@光'},{'literal':1}]});self.assertEqual([s['resource']for s in self.steps if s['kind']=='light_gain'and s['show']],['SHGET01'])
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after36-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),49)
 def test_17_raw_pngs_one_cd_alias_and_212_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after36/provenance.json')['assets'];self.assertEqual(len(rows),18);raw=[r for r in rows if r['resource']!='FGCD07'];self.assertEqual(len({r['output']for r in raw}),17);self.assertEqual(len({r['sha256']for r in raw}),17)
  for r in raw:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['kind']=='sprite':self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.size),[1448,1086]);self.assertEqual(list(im.getchannel('A').point(lambda n:255 if n>=128 else 0).getbbox()),r['opaque_bounds'])
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  alias=next(r for r in rows if r['resource']=='FGCD07');self.assertEqual(alias['output'],'assets/art/after34/FGCD01_ZH.png');self.assertEqual(alias['alias_of'],'FGCD01_ZH');self.assertFalse((BASE/'assets/art/after36/FGCD07.png').exists());self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  reuse=read('assets/art/after36-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(39,18,21,17))
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),212);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
