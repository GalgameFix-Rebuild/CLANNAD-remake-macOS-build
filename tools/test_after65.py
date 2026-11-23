"""Incremental first cry, bedside CG and original open dialogue switch."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after65 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after65')
class AfterFirstCryTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after64-complete-v5.json');c.old_story=read('assets/story/opening-after64-complete-v5.json');c.score=read('assets/direction/opening-after65-complete-v5.json');c.story=read('assets/story/opening-after65-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_51_original_messages_77_events_13_voices_and_no_invented_effects(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(51,77));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),13);self.assertFalse(any(s['kind']in['choice','call','return','light_gain','sound','ambient']for s in self.steps))
  metadata=[x for x in self.steps if x['kind']=='unsupported'];self.assertEqual([(x['command'],x['classification'])for x in metadata],[('@WINDOW_CLOSE_OFF','nonvisual_metadata')])
  byid={n['id']:n for n in self.nodes}
  for tid,bg in [('19102300','BG244BM'),('19102400','BG244BM'),('19102410','FGNG15E'),('19102500','FGNG15E'),('19102510','FGNG15A'),('19102770','FGNG15A'),('19102780','FGNG15C'),('19102800','FGNG15C')]:self.assertEqual(byid['after-story.'+tid]['background'],bg)
  self.assertTrue(all(not n['portraits']for n in self.nodes));self.assertEqual(self.steps[-2]['node_id'],'after-story.19102800');self.assertIn('680115400',voices);self.assertIn('680115500',voices)
  self.assertEqual([x['resource']for x in self.steps if x['kind']=='music'],['BGM02B']);self.assertEqual([(x['kind'],x.get('close_window'),x.get('duration_ms'))for x in self.steps if x['source']['line']in[4936,4937]],[('scene_window',False,None),('unsupported',None,None),('scene',False,500)])
 def test_previous_labor_night_continues_and_bad_ending_stays_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-labor-night':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19102290':self.assertEqual(b['next'],'after-story.19102300');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19102290':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19102290'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19102800'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_existing_34_authored_prefixes_reused_and_undated_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[]);witness=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),34);self.assertEqual({w['profile_index']for w in witness['witnesses']},set(range(11)));self.assertFalse((BASE/'assets/direction/after65-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after65-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),18)
 def test_four_raw_opaque_images_original_voice_bytes_and_music_loop(self):
  import subprocess
  from PIL import Image
  rows=read('assets/art/after65/provenance.json')['assets'];self.assertEqual({r['resource']for r in rows},{'BG244BM','FGNG15E','FGNG15A','FGNG15C'});self.assertEqual(len(rows),4)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertFalse(r['alpha']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after65-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(4,4,0,4));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  voices={x['clip_id']for x in self.steps if x['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
  music=audio['assets/audio/BGM02B.ogg'];self.assertEqual(hashlib.sha256((BASE/music['output']).read_bytes()).hexdigest(),music['sha256']);loop=next(t for t in read('assets/audio/music-loops.json')['tracks']if t['resource']=='BGM02B');self.assertEqual(loop['asset_sha256'],music['sha256']);self.assertEqual(loop['source']['text'],(BASE/loop['source']['path']).read_text(encoding='utf-8-sig').splitlines()[loop['source']['line']-1]);self.assertLess(loop['loop_frame'],loop['end_frame'])
if __name__=='__main__':unittest.main()
