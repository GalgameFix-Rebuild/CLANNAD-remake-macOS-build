"""Rain day, authored home-alone menu, original text/audio and narrow art scope."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after20 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after20')
class AfterRainDayOffTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after19-complete-v5.json');c.old_story=read('assets/story/opening-after19-complete-v5.json');c.score=read('assets/direction/opening-after20-complete-v5.json');c.story=read('assets/story/opening-after20-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_106_original_messages_176_events_and_both_menu_texts(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(106,176));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
  choices=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(choices),1);self.assertEqual([o['text_id'] for o in choices[0]['options']],[19023970,19023980])
  for o in choices[0]['options']:self.assertEqual(o['text'],rows[o['text_id']][3] or rows[o['text_id']][2])
 def test_previous_boundary_and_new_option_targets_keep_old_endings_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0512':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19023490':self.assertEqual(b['next'],'after-story.19023510')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19023490':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19023490'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19024610'})
  self.assertEqual(self.score['menu_entries'][:-1],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);owner=next(n for n in self.nodes if n['id']=='after-story.19023950');self.assertIsNone(owner['next']);self.assertEqual([o['target'] for o in owner['choices']],['after-story.19024000','after-story.19024130'])
  flag=[s for s in self.steps if s['kind']=='assign' and s['variable']=='@同棲編・タンスを漁った'];self.assertEqual(len(flag),1);self.assertEqual(flag[0]['value'],{'literal':1})
 def test_wednesday_navigation_original_rain_fades_tone_and_drawer_shake(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0512','SCLBP02','5月12日（周三）','SCLB0512_ZH'))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after20-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);self.assertEqual(len([r for r in meta['scenes'] if r['date']==CHAPTER_KEY]),19)
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@キャラ色'],[2,0]);rain=[s for s in self.steps if s['kind']=='ambient'];self.assertEqual(len(rain),1);self.assertEqual((rain[0]['resource'],rain[0]['channel'],rain[0]['fade_ms']),('AME',0,2000));self.assertTrue(any(s['kind']=='ambient_fade' and s['duration_ms']==3000 for s in self.steps));self.assertEqual([s['pattern'] for s in self.steps if s['kind']=='shake'],[3])
 def test_three_raw_backgrounds_five_reuses_and_13_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after20/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'BG044C','BG044CH','BG012R'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertEqual(r['actual_people'],[])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
    if 'A' in im.getbands():self.assertEqual(im.getchannel('A').getextrema(),(255,255))
   src=Path(r['generated_source'])
   if src.exists():self.assertTrue(src.is_symlink());self.assertEqual(src.resolve(),p)
  byid={r['resource']:r for r in rows};self.assertEqual(byid['BG044CH']['generation_reference'],byid['BG044C']['output'])
  reuse=read('assets/art/after20-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(8,3,5));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),13);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
