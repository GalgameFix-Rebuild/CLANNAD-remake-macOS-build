"""First workday, nested choices, source-bound tone and original audio."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after14 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after14')
class AfterFirstWorkdayTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after13-complete-v5.json');c.old_story=read('assets/story/opening-after13-complete-v5.json');c.score=read('assets/direction/opening-after14-complete-v5.json');c.story=read('assets/story/opening-after14-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_317_original_messages_and_615_events(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(317,615));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_old_prefix_closed_endings_and_both_authored_day_exits(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0506':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19013300':self.assertEqual(b['next'],'after-story.19013320')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19013300':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19013300'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19016080','after-story.19016650'})
  from compile_chapters import tokens
  lines={l for l,t in tokens('seen6800',*RANGES['seen6800']) if t=='GOTO #A0507'};jumps=[s for s in self.steps if s['kind']=='goto' and s['source']['line'] in lines];self.assertEqual(len(jumps),len(lines));self.assertTrue(all(s['target']==len(self.score['steps'])-1 for s in jumps));self.assertEqual(self.steps[-1]['next_scene'],'seen6800:0507')
 def test_thursday_calendar_both_menus_and_branch_navigation(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0506','SCLBP03','5月6日（周四）','SCLB0506_ZH'))
  self.assertEqual(self.score['menu_entries'][:-2],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);choices=[s for s in self.steps if s['kind']=='choice'];self.assertEqual([[o['text_id'] for o in s['options']] for s in choices],[[19015830,19015840],[19016160,19016170]])
  byid={n['id']:n for n in self.nodes}
  for owner,targets in [('after-story.19015810',['after-story.19015860','after-story.19016110']),('after-story.19016140',['after-story.19016190','after-story.19016590'])]:self.assertIsNone(byid[owner]['next']);self.assertEqual([c['target'] for c in byid[owner]['choices']],targets)
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after14-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),29);ids={r['entry_message'] for r in added};self.assertTrue({'after-story.19015810','after-story.19016140','after-story.19016080','after-story.19016650'}<=ids)
 def test_four_raw_backgrounds_25_reuses_and_117_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after14/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'BG044N1H','BG044Y','BG048','BG049B'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256'])
   with Image.open(p) as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   if Path(r['generated_source']).exists():self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
  reuse=read('assets/art/after14-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(29,4,25));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),117);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
 def test_original_apartment_sunset_lut_and_saved_engine_clock(self):
  shader=(BASE/'src/tone_curves.wgsl').read_text();record=next(r for r in read('reference/model/tone-curves.json')['records'] if r['index']==24)
  for channel in 'rgb':
   values=re.search(rf'const TONE_24_{channel}:.*?\(([^;]+)\);',shader)[1];self.assertEqual([int(v) for v in re.findall(r'(\d+)u',values)],record['channels'][channel])
  tones=[s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@キャラ色'];self.assertEqual(tones,[7,0])
  engine=[s for s in self.steps if s['kind']=='sound' and s['resource']=='ENGINE'];self.assertEqual(len(engine),1);self.assertTrue(engine[0]['resumable']);self.assertTrue(any(s['kind']=='ambient_fade' and s['duration_ms']==100 for s in self.steps))
if __name__=='__main__':unittest.main()
