"""Incremental graduation dialogue, inherited attendance and complete CG tail."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after44 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after44')
class AfterGraduationTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after43-complete-v5.json');c.old_story=read('assets/story/opening-after43-complete-v5.json');c.score=read('assets/direction/opening-after44-complete-v5.json');c.story=read('assets/story/opening-after44-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_402_original_messages_782_events_and_full_authored_cg_tail(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in(BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps)),(402,782));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2])
  self.assertFalse(any(s['kind']in['choice','call','return','light_gain','assign']for s in self.steps));self.assertFalse(any(s['kind']=='unsupported'and s['classification']!='nonvisual_metadata'for s in self.steps));self.assertEqual(sum(s['kind']=='scene_window'for s in self.steps),2)
  index=next(i for i,s in enumerate(self.steps)if s.get('node_id')=='after-story.19069990');tail=self.steps[index+1:];self.assertEqual([s['kind']for s in tail],['prepare_scene','scene','wait','music_fade','wait','goto']);self.assertEqual(tail[0]['resource'],'FGNG11');self.assertEqual(tail[1]['duration_ms'],2000);self.assertEqual(tail[2]['duration_ms'],8000);self.assertEqual(tail[3]['duration_ms'],7000);self.assertEqual(tail[4]['duration_ms'],3000)
 def test_prior_winter_saves_continue_with_unchanged_old_routes_and_menus(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6800:after-winter-illness':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19065900':self.assertEqual(b['next'],'after-story.19065910');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19065900':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19065900'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19069990'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_actual_school_witnesses_34_authored_prefixes_and_undated_navigation(self):
  profiles=read('assets/direction/after44-review-profiles.json');old=read('assets/direction/after34-review-profiles.json');self.assertEqual(profiles[:9],old);self.assertEqual(len(profiles),11);proof=read('assets/direction/after44-profile-witnesses.json');self.assertFalse(proof['synthetic']);self.assertFalse(proof['normal_progress_granted']);self.assertEqual(len(proof['additional_profiles']),2)
  for r in proof['additional_profiles']:
   self.assertEqual(r['actual_ending'],'chapter31.nagisa.18149930');self.assertTrue(r['actual_tomoyo_meeting_seen']);self.assertFalse(r['actual_misae_meeting_seen']);self.assertNotEqual(r['permanent_flags'].get('@子育て編クリアした'),1)
  w=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(w['synthetic']);self.assertFalse(w['normal_progress_granted']);self.assertEqual(w['baseline_prefixes'],33);self.assertEqual(len(w['witnesses']),34);self.assertEqual({r['profile_index']for r in w['witnesses']},set(range(11)));self.assertEqual({r['light']for r in w['witnesses']},{7,8,9});self.assertEqual(set().union(*(set(r['witness_messages'])for r in w['witnesses'])),{n['id']for n in self.nodes})
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps))
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after44-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'))
 def test_13_raw_pngs_33_reused_resources_and_191_original_voices(self):
  from PIL import Image
  rows=read('assets/art/after44/provenance.json')['assets'];self.assertEqual(len(rows),13);self.assertEqual([sum(r['kind']==k for r in rows)for k in['background','sprite','scene']],[3,4,6])
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(r['raw_generated_png_preserved'])
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['kind']=='sprite':self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(list(im.size),[1448,1086]);self.assertEqual(list(im.getchannel('A').point(lambda n:255 if n>=128 else 0).getbbox()),r['opaque_bounds'])
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   source=Path(r['generated_source'])
   if source.exists():self.assertTrue(source.is_symlink());self.assertEqual(source.resolve(),p)
  reuse=read('assets/art/after44-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(46,13,33,13));self.assertEqual(reuse['event_only_resources'],['BG046','FGNG11']);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  voices={m[1]for scene,bounds in RANGES.items()for _,text in tokens(scene,*bounds)if(m:=re.search(r'@KOE\(\s*(\d+)',text))};self.assertEqual(voices,{s['clip_id']for s in self.steps if s['kind']=='voice'});self.assertEqual(len(voices),191);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
