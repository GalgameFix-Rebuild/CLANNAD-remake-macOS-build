"""Incremental father-visit dialogue, three exits, old callee definitions and new clothes."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after35 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after35')
class AfterFatherVisitTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after34-complete-v5.json');c.old_story=read('assets/story/opening-after34-complete-v5.json');c.score=read('assets/direction/opening-after35-complete-v5.json');c.story=read('assets/story/opening-after35-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_542_original_messages_911_events_and_two_original_menus(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps)),(542,911));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  menus=[s for s in self.steps if s['kind']=='choice'];self.assertEqual([[o['text_id']for o in s['options']]for s in menus],[[19040840,19040850],[19043970,19043980]])
  for menu in menus:
   for o in menu['options']:self.assertEqual(o['text'],rows[o['text_id']][3]or rows[o['text_id']][2])
  self.assertIn('父亲',{n['speaker']for n in self.nodes});self.assertNotIn('親父',{n['speaker']for n in self.nodes});self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_previous_callee_routes_and_menus_stay_immutable_while_three_exits_are_bounded(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-june-stories':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19039960':self.assertEqual(b['next'],'after-story.19039970');self.assertEqual({k:v for k,v in a.items()if k not in ['next','alternatives']},{k:v for k,v in b.items()if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19039960':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19039960'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19041570','after-story.19044370','after-story.19045490'})
  self.assertEqual(self.score['menu_entries'][:-2],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertTrue(self.score['coverage']['after35_incremental']['prior_routes_and_menus_reused']);self.assertEqual(self.score['coverage']['after35_incremental']['new_message_nodes'],542)
  self.assertEqual(len([s for s in self.steps if s.get('next_scene')=='seen6800:after-father-visit']),1);self.assertFalse(any(s['kind']=='call'for s in self.steps));self.assertFalse(any(s['kind']in ['sound','ambient','light_gain']for s in self.steps));self.assertFalse(any(s['kind']=='assign'and s['variable']=='@光'for s in self.steps))
 def test_undated_navigation_and_original_choice_flags_and_sunset_tone(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps))
  self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'and s['variable']=='@キャラ色'],[4,0])
  flags=[s['variable']for s in self.steps if s['kind']=='assign'and s['variable']!='@キャラ色'];self.assertEqual(flags,['@同棲編・親父に会わなかった','@同棲編・親父に会ったけど途中で帰った'])
  reads={v['variable']for s in self.steps for v in s.values()if isinstance(v,dict)and'variable'in v};self.assertEqual(reads,{'@選択'})
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after35-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),51)
 def test_fifteen_raw_portraits_twenty_reuses_and_181_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after35/provenance.json')['assets'];self.assertEqual(len(rows),15);self.assertEqual(len({r['output']for r in rows}),15);self.assertEqual(len({r['sha256']for r in rows}),15)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertEqual(r['actual_people'],['古河渚']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda n:255 if n>=128 else 0).getbbox()),r['opaque_bounds'])
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after35-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(35,15,20));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  voices={m[1]for _,text in tokens('seen6800',*RANGES['seen6800'])if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),181)
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
