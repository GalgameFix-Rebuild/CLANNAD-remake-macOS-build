"""Incremental checks for the genuine Akio route second bakery day."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after85 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after85')
class AfterAkioTravelTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after84-complete-v5.json');c.old_story=read('assets/story/opening-after84-complete-v5.json');c.score=read('assets/direction/opening-after85-complete-v5.json');c.story=read('assets/story/opening-after85-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all430_original_messages_733_events_143_voices_and_original_effects(self):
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
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(430,430,733,143));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],dict(scene=scene,line=line,text_id=tid));self.assertEqual(n['text'],text[tid][3]or text[tid][2]);self.assertTrue(n['id'].startswith('akio-after.'))
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertEqual([s['kind']for s in self.steps[:7]],['chapter','music_fade','scene','wait','prepare_scene','scene','voice']);self.assertEqual((self.steps[2]['resource'],self.steps[2]['duration_ms'],self.steps[3]['duration_ms'],self.steps[4]['resource']),('KURO',500,1000,'BG005'))
  self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[3000]*7);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[1000]);self.assertFalse(any(s['kind']in['unsupported','sound','ambient','light_gain','call','return']for s in self.steps));self.assertEqual([s['value']['literal']for s in self.steps if s['kind']=='assign'],[6,3,6,3,0]);self.assertEqual(sum(s['kind']=='choice'for s in self.steps),1);self.assertEqual([o['text_id']for s in self.steps if s['kind']=='choice'for o in s['options']],[12004500,12004510]);self.assertFalse(any(s.get('filter_mode')=='sepia'for s in self.steps))
 def test_only_previous_Akio_boundary_opens_and_parenting_ending_stays_closed(self):
  opened=[]
  for pc,(a,b)in enumerate(zip(self.old['steps'],self.score['steps'])):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps']):
     if a.get('next_scene')=='seen7200:after-first-bakery-day':opened.append(pc)
     else:expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  self.assertEqual(len(opened),1)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='akio-after.12004430':self.assertEqual((b['next'],b['alternatives']),('akio-after.12004440',['akio-after.12004440']));self.assertEqual({k:v for k,v in a.items()if k not in ['next','alternatives']},{k:v for k,v in b.items()if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'akio-after.12004430':len(self.old['steps'])});self.assertIn('fantasy.01010260',self.score['terminal_messages']);self.assertIsNone(next(n for n in self.story['nodes']if n['id']=='fantasy.01010260')['next']);self.assertEqual(self.score['entry_points'],self.old['entry_points'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
 def test_actual_completed_progress_and_both_waking_paths_and_undated_timeline(self):
  from export_timeline import validate_timeline
  profiles=read('assets/direction/after83-completion-profiles.json');proof=read('assets/direction/after83-completion-provenance.json');self.assertEqual(len(profiles),24);self.assertEqual(proof['runtime_completions'],136);self.assertEqual(proof['source_score_fingerprint'],'c47686543c32c01a');self.assertFalse(proof['synthetic_flags']);self.assertEqual({p['flags']['@光']for p in profiles},{8,9,10,11,12});self.assertEqual(sum(p['flags']['@光']>10 for p in profiles),10)
  by={n['id']:n for n in self.nodes};covered=set()
  for morning,count in [(0,381),(1,391)]:
   id='akio-after.12004440';seen=set()
   while id:
    self.assertNotIn(id,seen);seen.add(id);n=by[id];id=n['choices'][morning]['target']if n.get('choices')else n['next']
   self.assertEqual(len(seen),count);covered|=seen
  self.assertEqual(covered,set(by));self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);validate_timeline(read('assets/story/timeline-after85-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),135);self.assertEqual((self.nodes[-1]['background'],self.nodes[-1]['portraits'],self.nodes[-1]['music_resource']),('BG002N1',[],'BGM01'))
  for n in self.nodes:self.assertEqual(self.score['review_routes'][n['id']]['initial_flags'].get('@@２７日早苗さんとレジ打った',0),0)
 def test_three_raw_pajama_variants_37_direct_reuses_and_original_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after85/provenance.json')['assets'];self.assertEqual(len(rows),3);self.assertTrue(all(r['alpha']for r in rows));self.assertEqual(len({r['sha256']for r in rows}),3);reuse=read('assets/art/after85-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(40,3,37,3))
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertEqual(im.size,(1086,1448));self.assertEqual(im.getchannel('A').getextrema(),(0,255))
   with Image.open(BASE/r['reference']).convert('RGBA')as im:b=list(im.getchannel('A').point(lambda a:255 if a>=128 else 0).getbbox());self.assertEqual(b,r['source_opaque_bounds']);self.assertEqual((r['screen_top'],r['screen_bottom']),(b[1]*.75,b[3]*.75))
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {s['clip_id']for s in self.steps if s['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
