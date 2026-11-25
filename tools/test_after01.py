"""After Story opening: separate entry, original inheritance and incremental media."""
import copy,csv,hashlib,json,re,unittest
from pathlib import Path
from after01 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY,TITLE

from chapter_test_fixture import fixture_reader
read=fixture_reader('after01')
class AfterOpeningTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-school-routes-complete-v5.json');c.score=read('assets/direction/opening-after01-complete-v5.json');c.story=read('assets/story/opening-after01-complete-v5.json');c.old_story=read('assets/story/opening-school-routes-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_exact_original_text_and_150_messages(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
    if m:expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual(len(self.nodes),150);self.assertEqual(len(self.steps),326);self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertEqual(sum(n['source']['scene']=='seen6800' for n in self.nodes),115)
 def test_normal_school_progress_uses_earned_flags_on_every_playthrough(self):
  from tempfile import TemporaryDirectory
  from after_story_profiles import completed_profile
  with TemporaryDirectory() as folder:
   path=Path(folder)/'school.json'
   baseline,donation=completed_profile(self.old,path)
   runs=json.loads(path.read_text())
  for run in runs:
   self.assertEqual(run['actual_ending'],run['requested_witness'])
   self.assertEqual(run['permanent_flags'].get('@トゥルーエンドを見た',0),0)
  self.assertEqual(baseline['@渚シナリオをクリアした'],1)
  self.assertEqual(baseline['@光'],7)
  self.assertEqual(donation['@ヒトデは親父にあげた'],1)
 def test_all_old_stages_and_endings_remain_closed(self):
  end=len(self.score['steps'])
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if expected.get(key)==len(self.old['steps']):expected[key]=end
   self.assertEqual(expected,b)
  self.assertEqual(self.story['nodes'][:len(self.old_story['nodes'])],self.old_story['nodes'])
  self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19001170'})
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT)
  self.assertEqual(rev['identity_through'],len(self.old['steps']));self.assertEqual(rev['finished_cursors'],{})
  self.assertEqual(self.story['additional_starts'],['fantasy.01007910']);entry=self.score['entry_points']['after-story'];self.assertEqual(entry,dict(cursor=len(self.old['steps']),first_message='fantasy.01007910',title=TITLE))
 def test_original_notice_and_reconstructed_permanent_data(self):
  from after_story_profiles import permanent_names
  flags=permanent_names();self.assertEqual(len(flags),46);self.assertEqual(self.score['persistent_flags'],flags)
  profiles=read('assets/direction/after01-review-profiles.json');proof=read('assets/direction/after01-profile-witnesses.json')
  self.assertEqual(len(profiles),2);self.assertTrue(proof)
  self.assertEqual([p['flags']['@ヒトデは親父にあげた'] for p in profiles],[0,1])
  self.assertTrue(all(set(p['flags'])<=set(flags) for p in profiles));self.assertTrue(all(len([k for k in p['flags'] if k.startswith('@@')])==14 for p in profiles))
  cards=read('assets/story/native-captions.json');self.assertEqual(cards['AFTER_INHERIT']['chinese'],'游戏将以渚线的游戏进度开始。')
  self.assertTrue(any(s['kind']=='graphic_caption' and s['resource']=='AFTER_INHERIT' and s['source']['file']=='_system_dialog.ss' for s in self.steps))
  self.assertTrue(any(s['kind']=='wait' and s['duration_ms']==3000 and not s['interruptible'] for s in self.steps))
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_independent_timeline_root_and_eleven_chapter_anchors(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');timeline=read('assets/story/timeline-after01-complete-v5.json');validate_timeline(timeline,self.story,self.score,meta)
  self.assertEqual(set(timeline['entry_nodes']),{'school','after-story'})
  added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),11)
  points=read('assets/story/checkpoints.json');p={r['node_id'] for r in points if r['group']==37};self.assertTrue({r['entry_message'] for r in added}<=p)
  self.assertTrue(all(self.score['review_routes'][n['id']]['start_cursor']==len(self.old['steps']) for n in self.nodes))
  self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['review_group'],37)
 def test_one_raw_new_background_and_54_original_voices(self):
  arts=read('assets/art/after01/provenance.json')['assets'];self.assertEqual(len(arts),1);r=arts[0];self.assertEqual(r['resource'],'BG315')
  self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
  manifest={a['resource']:a for a in read('assets/art/chapter-provenance.json')};self.assertEqual(manifest['BG315'],r);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  oldvoices={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'}-oldvoices;self.assertEqual(len(voices),54)
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
