"""Original Sunday, both choices, real sprite variants and Sunday flag zero."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after17 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after17')
class AfterSundayTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after16-complete-v5.json');c.old_story=read('assets/story/opening-after16-complete-v5.json');c.score=read('assets/direction/opening-after17-complete-v5.json');c.story=read('assets/story/opening-after17-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_400_original_messages_and_776_events(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(400,776));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_previous_boundary_both_new_endings_and_original_choice_targets(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0509':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19018610':self.assertEqual(b['next'],'after-story.19018630')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19018610':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19018610'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19022280','after-story.19022720'})
  self.assertEqual(self.score['menu_entries'][:-2],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);byid={n['id']:n for n in self.nodes}
  for id,targets in [('after-story.19019730',['after-story.19019780','after-story.19020210']),('after-story.19021420',['after-story.19021470','after-story.19022300'])]:self.assertIsNone(byid[id]['next']);self.assertEqual([o['target'] for o in byid[id]['choices']],targets)
 def test_original_sunday_zero_maps_to_sunday_vignette_and_navigation(self):
  from export_timeline import validate_timeline
  weekday=next(s for s in self.steps if s['kind']=='assign' and s['variable']=='@日付曜日');self.assertEqual(weekday['value'],{'literal':0})
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0509','SCLBP06','5月9日（周日）','SCLB0509_ZH'))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after17-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),30)
  ids={r['entry_message'] for r in added};self.assertTrue({'after-story.19019730','after-story.19021420','after-story.19022280','after-story.19022720'}<=ids)
 def test_six_raw_pngs_40_reuses_and_190_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after17/provenance.json')['assets'];self.assertEqual({r['resource'] for r in rows},{'CGAK18','CGAK21E','CGNG16BZ','CGNG17BZ','CGNG19B','SCLBP06'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256'])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.mode,'RGBA');self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertAlmostEqual(im.width/im.height,410/910,delta=.005)
   if Path(r['generated_source']).exists():self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
  byid={r['resource']:r for r in rows};self.assertEqual(byid['CGNG17BZ']['generation_reference'],byid['CGNG16BZ']['output']);self.assertEqual(byid['CGNG17BZ']['size'],byid['CGNG16BZ']['size']);self.assertEqual(byid['CGNG19B']['layout_reference'],'CGNG16B')
  reuse=read('assets/art/after17-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(46,6,40));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),190);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
