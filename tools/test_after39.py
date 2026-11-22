"""Incremental father conditions, real endings, proposal music and three backgrounds."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after39 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after39')
class AfterProposalTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after38-complete-v5.json');c.old_story=read('assets/story/opening-after38-complete-v5.json');c.score=read('assets/direction/opening-after39-complete-v5.json');c.story=read('assets/story/opening-after39-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_248_original_messages_408_events_and_inline_music_before_dialogue(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(248,408));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertFalse(any(s['kind']in['choice','call','return','light_gain']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps))
  i=next(i for i,s in enumerate(self.steps)if s.get('node_id')=='after-story.19056900');self.assertEqual(self.steps[i-1]['kind'],'music');self.assertEqual(self.steps[i-1]['resource'],'BGM25B');self.assertEqual(self.steps[i-1]['source'],self.steps[i]['source']);self.assertEqual(self.steps[i]['source']['line'],14940)
 def test_previous_phone_save_continuation_prior_routes_and_two_distinct_exits(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-summer-phone-call':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19055020':self.assertEqual(b['next'],'after-story.19055030');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19055020':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19055020'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19055830','after-story.19057520'})
  exits=[s for s in self.steps if s['kind']=='goto'and s.get('next_scene')];self.assertEqual([(s['next_scene'],s['source']['line'])for s in exits],[('seen6800:ending',14725),('seen6800:after-proposal',15075)]);self.assertTrue(all(s['target']==len(self.score['steps'])for s in exits))
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_undated_three_real_father_prefixes_and_navigation(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));self.assertFalse(any(s['kind']=='assign'and s['variable']=='@光'for s in self.steps))
  witness=read('assets/direction/after39-prefix-witnesses.json');self.assertFalse(witness['synthetic']);self.assertFalse(witness['normal_progress_granted']);self.assertEqual(len(witness['witnesses']),3);self.assertEqual({tuple(w['inherited_flags'].values())for w in witness['witnesses']},{(0,0),(0,1),(1,0)});self.assertEqual(set().union(*(set(w['witness_messages'])for w in witness['witnesses'])),{n['id']for n in self.nodes});self.assertTrue(all(w['profile_index']==0 and all(i in[0,1,2]for i in w['choices'])for w in witness['witnesses']))
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after39-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),37)
 def test_three_raw_backgrounds_13_reuses_and_78_source_voices(self):
  from PIL import Image
  rows=read('assets/art/after39/provenance.json')['assets'];self.assertEqual(len(rows),3);self.assertEqual({r['resource']for r in rows},{'BG056','BG135','BG155'})
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.003)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after39-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(16,3,13,3));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),78);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
  self.assertTrue((BASE/'assets/audio/voice-643013320.ogg').exists());self.assertIn('BGM25B',{r['resource']for r in read('assets/audio/music-loops.json')['tracks']})
if __name__=='__main__':unittest.main()
