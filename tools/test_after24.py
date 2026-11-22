"""Original Sunday mock-exam day, outing choice, scaffolding and Sanae expression."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after24 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after24')
class AfterMockExamAndOutingTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after23-complete-v5.json');c.old_story=read('assets/story/opening-after23-complete-v5.json');c.score=read('assets/direction/opening-after24-complete-v5.json');c.story=read('assets/story/opening-after24-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_308_original_messages_612_events_and_both_menu_texts(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(308,612));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
  choices=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(choices),1);self.assertEqual([o['text_id'] for o in choices[0]['options']],[19028900,19028910])
  for o in choices[0]['options']:self.assertEqual(o['text'],rows[o['text_id']][3] or rows[o['text_id']][2])
 def test_previous_boundary_and_new_option_targets_keep_old_endings_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0516':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19028040':self.assertEqual(b['next'],'after-story.19028060')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19028040':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19028040'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19031230'})
  self.assertEqual(self.score['menu_entries'][:-1],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);owner=next(n for n in self.nodes if n['id']=='after-story.19028880');self.assertIsNone(owner['next']);self.assertEqual([o['target'] for o in owner['choices']],['after-story.19028930','after-story.19028970'])
  flag=[s for s in self.steps if s['kind']=='assign' and s['variable']=='@同棲編・クモ入れるの反対した'];self.assertEqual(len(flag),1);self.assertEqual(flag[0]['value'],{'literal':1})
 def test_sunday_navigation_reuses_calendar_and_retains_authored_shake(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0516','SCLBP06','5月16日（周日）','SCLB0516_ZH'))
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@日付曜日'],[0])
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after24-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);self.assertEqual(len([r for r in meta['scenes'] if r['date']==CHAPTER_KEY]),36)
  self.assertFalse(any(s['kind'] in ['sound','ambient','flash'] for s in self.steps));self.assertEqual([s['pattern'] for s in self.steps if s['kind']=='shake'],[1])
 def test_two_raw_assets_28_reuses_and_145_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after24/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'BG035A','CGSN25E'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256'])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(r['actual_people'],['Sanae Furukawa'])
    else:self.assertEqual(r['actual_people'],[]);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   src=Path(r['generated_source'])
   if src.exists():self.assertTrue(src.is_symlink());self.assertEqual(src.resolve(),p)
  reuse=read('assets/art/after24-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(30,2,28));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),145);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
