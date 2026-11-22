"""Complete rainy Tuesday and its previous production boundary, without new choices."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after19 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after19')
class AfterRainyTuesdayTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after18-complete-v5.json');c.old_story=read('assets/story/opening-after18-complete-v5.json');c.score=read('assets/direction/opening-after19-complete-v5.json');c.story=read('assets/story/opening-after19-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_64_original_messages_and_140_events(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(64,140));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps));self.assertFalse(any(s['kind']=='choice' for s in self.steps))
 def test_previous_boundary_continues_and_old_true_endings_stay_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0511':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  boundaries={'after-story.19022840'}
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id'] in boundaries:self.assertEqual(b['next'],'after-story.19022860');self.assertEqual(b['alternatives'],['after-story.19022860'])
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps']) for id in boundaries})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19023490'});self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_tuesday_calendar_and_all_new_navigation(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0511','SCLBP07','5月11日（周二）','SCLB0511_ZH'))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after19-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),13)
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@キャラ色'],[2,0]);engine=[s for s in self.steps if s['kind']=='sound' and s['resource']=='ENGINE'];self.assertEqual(len(engine),1);self.assertTrue(engine[0]['resumable']);self.assertTrue(any(s['kind']=='ambient_fade' and s['duration_ms']==100 for s in self.steps))
 def test_four_raw_weather_and_calendar_images_12_reuses_and_20_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after19/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'BG049C','BG049R','BG048C','SCLBP07'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertEqual(r['actual_people'],[])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,410/910 if r['resource']=='SCLBP07' else 16/9,delta=.005)
    if 'A' in im.getbands():self.assertEqual(im.getchannel('A').getextrema(),(255,255))
   src=Path(r['generated_source'])
   if src.exists():self.assertTrue(src.is_symlink());self.assertEqual(src.resolve(),p)
  reuse=read('assets/art/after19-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(16,4,12));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),20);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
