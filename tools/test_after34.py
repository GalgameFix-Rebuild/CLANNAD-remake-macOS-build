"""Incremental June source, called-story, genuine-profile and shared-art checks."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after34 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after34')
class AfterJuneTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after33-complete-v5.json');c.old_story=read('assets/story/opening-after33-complete-v5.json');c.score=read('assets/direction/opening-after34-complete-v5.json');c.story=read('assets/story/opening-after34-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_1891_original_speech_clauses_join_into_1889_nodes_and_five_original_menus(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    if m:=re.search(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(self.nodes),len(self.steps),len(expected)),(1889,3680,1891))
  clauses=[p for n in self.nodes for p in n.get('parallel',[n])];self.assertEqual(set(expected),{n['id'] for n in clauses});self.assertEqual(len([n for n in self.nodes if 'parallel'in n]),2)
  for n in clauses:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  menus=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(menus),5)
  for menu in menus:
   self.assertEqual(len(menu['options']),2)
   for o in menu['options']:self.assertEqual(o['text'],rows[o['text_id']][3] or rows[o['text_id']][2])
  self.assertEqual({s['clip_id'] for s in self.steps if s['kind']=='voice'},voices);self.assertEqual(len(voices),984)
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_previous_ends_resume_into_calls_and_returns_without_opening_old_route_endings(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:after-father-stage':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  boundaries={'after-story.19038770','after-story.19039750'}
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']in boundaries:self.assertEqual(set(a)-{'next','alternatives'},set(b)-{'next','alternatives'});self.assertEqual({k:v for k,v in a.items() if k not in ['next','alternatives']},{k:v for k,v in b.items() if k not in ['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps']) for id in boundaries})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19039960'})
  calls=[s for s in self.steps if s['kind']=='call'];self.assertEqual([s['scene_file'] for s in calls],['seen7000','seen7100','seen7100']);self.assertEqual(calls[1]['target'],calls[2]['target']);self.assertTrue(all(s['target']<len(self.score['steps']) for s in calls));self.assertEqual(len([s for s in self.steps if s['kind']=='return']),6)
  self.assertEqual(len([s for s in self.steps if s.get('next_scene')=='seen6800:after-june-stories']),1)
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(s['kind'].startswith('calendar') for s in self.steps))
  self.assertEqual(len([s for s in self.steps if s['kind']=='sound' and s['resource']=='ENGINE' and s.get('resumable')]),2)
  covers=[s['resource'] for s in self.steps if s['kind']=='prepare_scene' and s['resource'].startswith('FGCD')];self.assertEqual(covers,[f'FGCD{i:02}_ZH' for i in range(1,7)])
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after34-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'))
 def test_nine_genuine_profiles_and_separate_future_only_predicate_fixture(self):
  profiles=read('assets/direction/after34-review-profiles.json');old=read('assets/direction/after11-review-profiles.json');self.assertEqual(profiles[:7],old);self.assertEqual(len(profiles),9)
  witness=read('assets/direction/after34-profile-witnesses.json');self.assertEqual(len(witness['additional_profiles']),2)
  import subprocess,sys
  subprocess.run([sys.executable,str(BASE/'tools/recover_after34_profiles.py')],cwd=BASE,stdout=subprocess.DEVNULL,check=True)
  for row,p in zip(witness['additional_profiles'],profiles[7:]):
   self.assertEqual(row['actual_ending'],'chapter31.nagisa.18149930');self.assertTrue(row['normal_after_story_unlock_kept']);self.assertEqual(p['flags']['@光'],7);self.assertEqual(p['flags']['@@早苗さんを好きだと開き直った'],0);self.assertNotIn('@子育て編クリアした',p['flags'])
  cases=read('assets/direction/after34-conditional-fixtures.json')['fixtures'];self.assertEqual(len(cases),1);case=cases[0];self.assertTrue(case['synthetic']);self.assertFalse(case['normal_progress_granted']);self.assertEqual(case['overrides'],{'@子育て編クリアした':1});self.assertEqual(len(case['expected_exclusive_messages']),7)
  stats=self.score['coverage']['after34_incremental'];self.assertEqual((stats['genuine_profiles'],stats['synthetic_predicate_fixtures']),(9,1))
  # Of earlier local After Story choices, only this flag is read in June.
  reads={v['variable'] for s in self.steps for v in s.values() if isinstance(v,dict) and 'variable'in v};self.assertEqual({v for v in reads if v.startswith('@同棲編')},{'@同棲編・不能疑惑好きに思わせておいた'})
 def test_eight_raw_pngs_thirteen_logical_resources_and_six_native_album_titles(self):
  from PIL import Image
  rows=read('assets/art/after34/provenance.json')['assets'];self.assertEqual(len(rows),13);self.assertEqual(len({r['output'] for r in rows}),8)
  for r in rows:
   p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256'])
   with Image.open(p) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
   src=Path(r['generated_source'])
   if src.exists():self.assertTrue(src.is_symlink());self.assertEqual(src.resolve(),p)
  albums=[r for r in rows if r['resource'].startswith('FGCD')];self.assertEqual(len({r['output'] for r in albums}),1);self.assertEqual(len({r['sha256'] for r in albums}),1)
  titles=read('assets/story/album-covers.json');self.assertEqual(set(titles),{r['resource'] for r in albums});self.assertEqual(len({v['chinese'] for v in titles.values()}),6);self.assertEqual(len({v['japanese'] for v in titles.values()}),6);self.assertEqual([k for k,v in titles.items() if v.get('blue_backdrop')],['FGCD06_ZH'])
  reuse=read('assets/art/after34-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(109,13,96));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
if __name__=='__main__':unittest.main()
