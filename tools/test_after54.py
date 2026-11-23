"""Incremental home-birth plan, source midwife/checkup and sunset walk."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after54 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after54')
class AfterHomeBirthPlanTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after53-complete-v5.json');c.old_story=read('assets/story/opening-after53-complete-v5.json');c.score=read('assets/direction/opening-after54-complete-v5.json');c.story=read('assets/story/opening-after54-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_195_original_messages_410_events_105_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(195,410));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),105);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','unsupported','sound','ambient']for s in self.steps))
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19087310','KURO'),('19087320','BG144AH'),('19087380','BG144AN1'),('19087720','BG049'),('19087960','BG102'),('19088580','BG144A'),('19088820','BG141'),('19088940','KURO'),('19089100','BG133Y')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  self.assertEqual(byid['after-story.19088240']['portraits'],['CGSN10AH']);self.assertEqual(byid['after-story.19088320']['portraits'],['CGAK17AT']);self.assertEqual(byid['after-story.19088200']['portraits'],[]);self.assertEqual(byid['after-story.19088580']['portraits'],[]);self.assertEqual(byid['after-story.19088940']['portraits'],[]);self.assertEqual(byid['after-story.19088940']['speaker'],'助产士');self.assertEqual(byid['after-story.19087490']['voice'],'680102861');self.assertNotIn('680102860',voices)
  self.assertTrue(any(s['kind']=='scene'and s.get('portraits')==['CGAK15AT']and s.get('effect_id')==20 and s.get('duration_ms')==0 for s in self.steps))
  self.assertEqual(self.steps[1]['resource'],'KURO');self.assertEqual(self.steps[1]['source']['line'],1056);self.assertTrue(self.steps[1]['close_window']);self.assertEqual(self.steps[-3]['resource'],'KURO');self.assertEqual(self.steps[-2]['effect_id'],4)
 def test_previous_late_august_care_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-august-care':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19087300':self.assertEqual(b['next'],'after-story.19087310');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19087300':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19087300'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19089250'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[4,0]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after54-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after54-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),43)
 def test_three_raw_pngs_36_reuses_layouts_and_original_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after54/provenance.json')['assets'];self.assertEqual({r['resource']for r in rows},{'BG144AN1','CGAK17AT','CGSN10AH'});self.assertEqual(len(rows),3);layout={a[0]:a for line in(BASE/'assets/art/chapter-layout.tsv').read_text().splitlines()if(a:=line.split('\t'))}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.size,(1448,1086));self.assertEqual(im.mode,'RGBA');self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.getchannel('A').point(lambda n:255 if n>=128 else 0).getbbox()),r['opaque_bounds']);self.assertEqual(layout[r['resource']][-2:],layout[r['layout_reference']][-2:])
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after54-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(39,3,36,3));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
