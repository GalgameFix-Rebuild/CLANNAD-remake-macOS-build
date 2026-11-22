"""Original overtime day, nine menu paths, lantern variants and original media."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after21 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after21')
class AfterOvertimeTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after20-complete-v5.json');c.old_story=read('assets/story/opening-after20-complete-v5.json');c.score=read('assets/direction/opening-after21-complete-v5.json');c.story=read('assets/story/opening-after21-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_158_original_messages_349_events_and_nine_menu_labels(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps)),(158,349));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
  choices=[s for s in self.steps if s['kind']=='choice'];self.assertEqual([[o['text_id'] for o in s['options']] for s in choices],[[19025270,19025280,19025290],[19025350,19025360,19025370],[19025750,19025760,19025770]])
  for s in choices:
   for o in s['options']:self.assertEqual(o['text'],rows[o['text_id']][3] or rows[o['text_id']][2])
 def test_previous_boundary_shared_labels_menu_targets_and_flags(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0513':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19024610':self.assertEqual(b['next'],'after-story.19024630')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19024610':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19024610'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19026510'});self.assertEqual(self.score['menu_entries'][:-3],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
  byid={n['id']:n for n in self.nodes}
  for id,targets in [('19025250',['19025310','19025650','19026020']),('19025330',['19025390','19025650','19026020']),('19025730',['19025390','19025810','19026020'])]:
   owner=byid['after-story.'+id];self.assertIsNone(owner['next']);self.assertEqual([o['target'] for o in owner['choices']],['after-story.'+t for t in targets])
  for name,count in [('@同棲編・創立者祭までは当てた',2),('@同棲編・先に牛追い祭りを選択した',1)]:
   flags=[s for s in self.steps if s['kind']=='assign' and s['variable']==name];self.assertEqual(len(flags),count);self.assertTrue(all(s['value']=={'literal':1} for s in flags))
 def test_thursday_navigation_original_night_tone_and_engine_clock(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0513','SCLBP03','5月13日（周四）','SCLB0513_ZH'))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after21-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);self.assertEqual(len([r for r in meta['scenes'] if r['date']==CHAPTER_KEY]),31)
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@キャラ色'],[9,0]);engine=[s for s in self.steps if s['kind']=='sound' and s['resource']=='ENGINE'];self.assertEqual(len(engine),1);self.assertTrue(engine[0]['resumable']);self.assertTrue(any(s['kind']=='ambient_fade' and s['duration_ms']==100 for s in self.steps))
 def test_three_raw_backgrounds_18_reuses_and_68_original_voices(self):
  from PIL import Image,ImageChops
  rows=read('assets/art/after21/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'BG049','BG049N','BG048N1'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertEqual(r['actual_people'],[])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
    if 'A' in im.getbands():self.assertEqual(im.getchannel('A').getextrema(),(255,255))
   src=Path(r['generated_source'])
   if src.exists():self.assertTrue(src.is_symlink());self.assertEqual(src.resolve(),p)
  byid={r['resource']:r for r in rows};self.assertEqual(byid['BG049N']['generation_reference'],byid['BG049']['output'])
  with Image.open(BASE/'reference/original/images/BG049/BG049.png') as a,Image.open(BASE/'reference/original/images/BG049B/BG049B.png') as b:self.assertEqual(ImageChops.difference(a.convert('RGB'),b.convert('RGB')).getbbox(),(845,201,1168,488))
  reuse=read('assets/art/after21-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(21,3,18));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),68);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
