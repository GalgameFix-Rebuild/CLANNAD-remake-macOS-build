"""Incremental summer-vacation source, inherited Yoshino dialogue and save joins."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after38 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after38')
class AfterSummerPhoneTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after37-complete-v5.json');c.old_story=read('assets/story/opening-after37-complete-v5.json');c.score=read('assets/direction/opening-after38-complete-v5.json');c.story=read('assets/story/opening-after38-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_168_original_messages_300_events_and_no_invented_choices(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(168,300));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertFalse(any(s['kind']in['choice','call','return','light_gain']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
 def test_four_old_boundaries_and_prior_routes_and_menus_preserved(self):
  boundaries={'after-story.19051160','after-story.19052970','after-story.19053170','after-story.19053310'}
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-summer-family-visit':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']in boundaries:self.assertEqual(b['alternatives'],sorted(set(a['alternatives'])|{'after-story.19053320'}));self.assertEqual(b['next'],b['alternatives'][0]);self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps'])for id in boundaries});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19055020'})
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links']);self.assertTrue(self.score['coverage']['after38_incremental']['prior_routes_and_menus_reused'])
 def test_undated_three_authored_yoshino_conditions_and_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertFalse(any(s['kind']=='assign'and s['variable']=='@光'for s in self.steps))
  witness=read('assets/direction/after38-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),3);self.assertEqual({tuple(w['inherited_flags'].values())for w in witness['witnesses']},{(0,0),(0,1),(1,0)});self.assertEqual(set().union(*(set(w['witness_messages'])for w in witness['witnesses'])),{n['id']for n in self.nodes});self.assertTrue(all(w['profile_index']in[0,5] and all(i in[0,1,2]for i in w['choices'])for w in witness['witnesses']))
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after38-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),27)
 def test_two_raw_backgrounds_13_reuses_55_voices_and_summer_loops(self):
  from PIL import Image
  rows=read('assets/art/after38/provenance.json')['assets'];self.assertEqual(len(rows),2);self.assertEqual({r['resource']for r in rows},{'BG133','BG148'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.003)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after38-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(15,2,13,2));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  import wave
  loops={r['resource']:r for r in read('assets/audio/music-loops.json')['tracks']}
  for resource,loop in [('BGM20B',8952),('BGM21',112052)]:
   r=loops[resource];self.assertEqual(r['loop_frame'],loop);self.assertEqual(r['start_frame'],0);self.assertEqual(hashlib.sha256((BASE/r['asset']).read_bytes()).hexdigest(),r['asset_sha256'])
   with wave.open(str(BASE/f'reference/original/audio/bgm/{resource}.wav'))as w:self.assertEqual((r['frame_count'],r['sample_rate'],r['channels']),(w.getnframes(),w.getframerate(),w.getnchannels()));self.assertEqual(r['end_frame'],w.getnframes())
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),55);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
