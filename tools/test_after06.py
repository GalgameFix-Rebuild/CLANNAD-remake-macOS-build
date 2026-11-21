"""After Story April10 source coverage, real inheritance and phase-specific date."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after06 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY

from chapter_test_fixture import fixture_reader
read=fixture_reader('after06')
class AfterApril10Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after05-complete-v5.json');c.old_story=read('assets/story/opening-after05-complete-v5.json');c.score=read('assets/direction/opening-after06-complete-v5.json');c.story=read('assets/story/opening-after06-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_79_original_messages_and_166_events(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if m:expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual(len(self.nodes),79);self.assertEqual(len(self.steps),166);self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_only_the_opening_production_boundary_continues(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0410':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19003450':self.assertEqual(b['next'],'after-story.19003470')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19003450':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19003450'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19004250'})
 def test_saturday_calendar_and_timeline_have_independent_identities(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['date_resource'],cal['label']),('B0410','SCLBP05','SCLB0410_ZH','4月10日（周六）'));self.assertEqual(cal['chapter_key'],CHAPTER_KEY)
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after06-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),9)
  entries=read('assets/story/checkpoints.json');self.assertTrue(any(e.get('calendar')=='B0410' and e['group']==37 for e in entries));self.assertTrue({a['entry_message'] for a in added}<={e['node_id'] for e in entries if e['group']==37})
 def test_two_raw_images_and_29_original_voices(self):
  arts=read('assets/art/after06/provenance.json')['assets'];self.assertEqual({r['resource'] for r in arts},{'SCLBP05','BG004A'})
  manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')}
  for r in arts:self.assertEqual(manifest[r['resource']],r);self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'}-prior;self.assertEqual(len(voices),29);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
