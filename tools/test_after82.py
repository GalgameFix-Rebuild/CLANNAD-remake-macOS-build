"""Incremental original winter journey,fullCGs and complete timed white outro."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after82 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after82')
class AfterWinterJourneyTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after81-complete-v5.json');c.old_story=read('assets/story/opening-after81-complete-v5.json');c.score=read('assets/direction/opening-after82-complete-v5.json');c.story=read('assets/story/opening-after82-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all139_original_messages_216_events_21_voices_and_exact_timed_outro(self):
  from compile_chapters import tokens,message_id
  text={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():text[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,t in tokens(scene,*bounds):
    for m in re.finditer(r'@mes\(\s*(\d+)',t):expected[message_id(scene,int(m[1]))]=(scene,line,int(m[1]))
    for m in re.finditer(r'@KOE\(\s*(\d+)',t):voices.add(m[1])
  self.assertEqual((len(expected),len(self.nodes),len(self.steps),len(voices)),(139,139,216,21));self.assertEqual({n['id']for n in self.nodes},set(expected))
  for n in self.nodes:
   scene,line,tid=expected[n['id']];self.assertEqual(n['source'],{'scene':scene,'line':line,'text_id':tid});self.assertEqual(n['text'],text[tid][3]or text[tid][2])
  self.assertEqual({s['clip_id']for s in self.steps if s['kind']=='voice'},voices);self.assertFalse(any(s['kind']in['choice','ambient','filter','light_gain','sound','call','return','portrait_schedule']for s in self.steps));unsupported=[s for s in self.steps if s['kind']=='unsupported'];self.assertEqual([(s['command'],s['classification'])for s in unsupported],[('@WINDOW_CLOSE_OFF','nonvisual_metadata')]);self.assertEqual([s['resource']for s in self.steps if s['kind']=='music'],['BGM26A']);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='music_fade'],[6000]);self.assertEqual([s['duration_ms']for s in self.steps if s['kind']=='wait'],[1000,500,5000,4000]);self.assertEqual([(s['variable'],s['value']['literal'])for s in self.steps if s['kind']=='assign'],[('@キャラ色',1),('@キャラ色',0)])
  self.assertEqual([s['kind']for s in self.steps[:7]],['chapter','prepare_scene','scene','wait','prepare_scene','scene','message']);self.assertEqual((self.steps[1]['resource'],self.steps[2]['duration_ms'],self.steps[4]['resource']),('KURO',1000,'BG244B'));last=next(i for i,s in enumerate(self.steps)if s.get('node_id')=='after-story.19138580');self.assertEqual([s['kind']for s in self.steps[last+1:]],['music_fade','wait','window','window','window','window','window','wait','assign','music','wait','goto']);w=[{k:v for k,v in s.items()if k not in['kind','source']}for s in self.steps if s['kind']=='window'];self.assertEqual(w,[{'animation_mode':1},{'animation_ms':1000},{'show':False},{'reset_mode':True},{'reset_time':True}]);late=next(s for s in self.steps if s['kind']=='scene'and s['source']['line']==8079);self.assertFalse(late['close_window']);self.assertEqual(RANGES,{'seen6802':(7836,8119)})
 def test_previous_hospital_live_finished_compatibility_and_prior_routes_immutable(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for k in ['target','false_target']:
    if a.get(k)==len(self.old['steps'])and a.get('next_scene')!='seen6802:after-town-and-family':expected[k]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19137190':self.assertEqual(b['next'],'after-story.19137200');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19137190':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19137190'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19138580'});self.assertIn('after-story.19055830',self.score['terminal_messages'])
  for id,r in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],r)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_undated_connected_timeline_source_resources_and_white_last_readable_state(self):
  from export_timeline import validate_timeline
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['first_message'],'after-story.19137200');self.assertFalse(any(s['kind'].startswith('calendar')for s in self.steps));validate_timeline(read('assets/story/timeline-after82-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(sum(s['date']==CHAPTER_KEY for s in read('assets/story/timeline-scenes.json')['scenes']),32)
  by={n['id']:n for n in self.nodes};self.assertEqual(by['after-story.19137200']['background'],'BG244B');self.assertEqual((by['after-story.19138580']['background'],by['after-story.19138580']['portraits'],by['after-story.19138580']['music_resource']),('SIRO',[],'BGM18B'));self.assertEqual({x for n in self.nodes for x in[n['background'],*n['portraits']]}-{'KURO','SIRO'},set(r['resource']for r in read('assets/art/after82-reuse.json')['resources_list']));self.assertTrue(any(s.get('next_scene')=='seen6802:after-winter-journey'for s in self.steps))
 def test_eight_raw_pngs_two_direct_reuses_actual_CG_people_and_original_voice_bytes(self):
  from PIL import Image
  art=read('assets/art/after82/provenance.json');rows=art['assets'];self.assertEqual((len(rows),sum(r['alpha']for r in rows)),(8,4));self.assertEqual(len({r['sha256']for r in rows}),8);self.assertEqual({r['resource']:r['people']for r in rows if r['kind']=='cg'},{'FGNG18A':['Tomoya Okazaki','Ushio Okazaki'],'FGNG18B':['Tomoya Okazaki','Ushio Okazaki']});reuse=read('assets/art/after82-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(10,8,2,8));scope=read('assets/story/after82-scope.json');old=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/art/chapter-provenance.json']));catalog={r['resource']:r for r in old}
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   with Image.open(p)as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(r['screen_top'],r['source_opaque_bounds'][1]*.75);self.assertEqual(r['screen_bottom'],r['source_opaque_bounds'][3]*.75)
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  for row in reuse['resources_list']:
   if not row['new']:self.assertEqual((row['output'],row['sha256']),(catalog[row['resource']]['output'],catalog[row['resource']]['sha256']))
  for a,b in [('BG233','BG033'),('BG241','BG041')]:
   with Image.open(BASE/f'reference/original/images/{a}/{a}.png')as x,Image.open(BASE/f'reference/original/images/{b}/{b}.png')as y:self.assertNotEqual(x.convert('RGBA').tobytes(),y.convert('RGBA').tobytes())
  voices={s['clip_id']for s in self.steps if s['kind']=='voice'};audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
