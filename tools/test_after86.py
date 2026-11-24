"""Incremental original hospital epilogue and source once-only Akio reward."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after86 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after86')
class AfterAkioPromiseTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after85-complete-v5.json');c.old_story=read('assets/story/opening-after85-complete-v5.json');c.score=read('assets/direction/opening-after86-complete-v5.json');c.story=read('assets/story/opening-after86-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all141_original_messages_261_events_35_active_voices_and_source_outro(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in(BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',t):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(141,141,261,35));self.assertEqual({n['id']for n in self.nodes},set(expected));self.assertNotIn('720006720',voices)
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual([s['kind']for s in self.steps[:3]],['chapter','music','message']);self.assertEqual(self.steps[1]['resource'],'BGM18B');self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[2500,7000]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[1000,1000,5000,154000,154000,5100,4800,2000]);self.assertFalse(any(s['kind']in ['choice','call','return','ambient']for s in self.steps));self.assertFalse(next(s for s in self.steps if s.get('node_id')=='akio-after.12010200')['wait_for_input']);self.assertEqual([s['classification']for s in self.steps if s['kind']=='unsupported'],['nonvisual_metadata']*2);self.assertEqual(sum(s['kind']=='scene_window'and not s['close_window']for s in self.steps),1)
  self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM18B','BGM17A','BGM33']);self.assertEqual(next(s for s in self.steps if s['kind']=='music'and s['resource']=='BGM33')['looping'],False);self.assertEqual([s['show']for s in self.steps if s['kind']=='route_credits'],[True,False]);self.assertEqual([s['resource']for s in self.steps if s['kind']=='sound'],['HGET']);self.assertEqual(next(s for s in self.steps if s['kind']=='light_gain'and s['show'])['resource'],'SHGET01')
 def test_only_previous_Akio_boundary_opens_and_both_parenting_true_gate_stay_bounded(self):
  opened=[]
  for pc,(a,b)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps']):
     if a.get('next_scene')=='seen7200:#Z01':opened.append(pc)
     else:expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  self.assertEqual(len(opened),1)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='akio-after.12008780':self.assertEqual((b['next'],b['alternatives']),('akio-after.12008790',['akio-after.12008790']));self.assertEqual({k:v for k,v in a.items()if k not in ['next','alternatives']},{k:v for k,v in b.items()if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'akio-after.12008780':len(self.old['steps'])});self.assertIn('fantasy.01010260',self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']=='fantasy.01010260')['next']);self.assertEqual(self.score['entry_points'],self.old['entry_points']);self.assertTrue(all(s['target']==len(self.score['steps'])for s in self.score['steps']if s.get('next_scene')=='seen6803'))
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
 def test_real_profile_origin_source_credit_clear_predicates_and_undated_timeline(self):
  from export_timeline import validate_timeline
  profiles=read('assets/direction/after83-completion-profiles.json');proof=read('assets/direction/after83-completion-provenance.json');self.assertEqual(len(profiles),24);self.assertEqual(proof['runtime_completions'],136);self.assertFalse(proof['synthetic_flags']);self.assertEqual({p['flags']['@光']for p in profiles},{8,9,10,11,12});self.assertEqual(sum(p['flags']['@光']>10 for p in profiles),10);self.assertTrue(all(p['flags'].get('@秋生シナリオをクリアした',0)==0 for p in profiles))
  branches=[s for s in self.steps if s['kind']=='branch'];self.assertEqual([(s['left']['variable'],s['op'],s['right']['literal'])for s in branches],[('@スタッフロール見た','==',1),('@秋生シナリオをクリアした','==',0)]);self.assertEqual([s['interruptible']for s in self.steps if s['kind']=='wait'and s['duration_ms']==154000],[True,False]);self.assertEqual(next(s for s in self.steps if s['kind']=='assign'and s['variable']=='@光')['value'],{'sum':[{'variable':'@光'},{'literal':1}]})
  f=read('assets/direction/after86-conditional-fixtures.json')['fixtures'][0];self.assertTrue(f['synthetic']);self.assertFalse(f['normal_progress_granted']);self.assertEqual(f['overrides'],{'@スタッフロール見た':0});self.assertFalse(f['expected_interruptible']);self.assertEqual(f['expected_exclusive_messages'],[])
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);validate_timeline(read('assets/story/timeline-after86-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),40);self.assertEqual((self.nodes[-1]['background'],self.nodes[-1]['portraits'],self.nodes[-1]['music_resource']),('FGSB12B',[],'BGM17A'))
 def test_nine_raw_variants_actual_CG_people_reuses_and_original_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after86/provenance.json')['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(9,4));self.assertEqual(len({r['sha256']for r in rows}),9);reuse=read('assets/art/after86-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(19,9,10,9));self.assertEqual(len(reuse['reused_cinematic_credit_strips']),3);people={r['resource']:r['people']for r in rows};self.assertEqual(people['FGSB02'],['Akio Furukawa']);self.assertEqual(people['FGSB12A'],['Sanae Furukawa']);self.assertEqual(people['FGSB12B'],['Sanae Furukawa'])
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.size,(1448,1086));self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005);self.assertTrue(im.mode=='RGB'or im.getchannel('A').getextrema()==(255,255))
   if r['alpha']:
    with Image.open(BASE/r['reference']).convert('RGBA')as im:b=list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox());self.assertEqual(b,r['source_opaque_bounds']);self.assertEqual((r['screen_top'],r['screen_bottom']),(b[1]*.75,b[3]*.75))
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {s['clip_id']for s in self.steps if s['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
