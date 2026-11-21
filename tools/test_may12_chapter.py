"""Incremental May12 source, retained old cursor interfaces and new media only."""
import hashlib,json,re,unittest
from may12 import BASE,NEW_SCENES,MAY11_FINGERPRINT
from chapter_test_fixture import fixture_reader
read = fixture_reader('may12')
class May12Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may11-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']}
 def test_four_complete_source_scripts_have_official_bilingual_text(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set()
  for scene in NEW_SCENES:
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
   for line,text in tokens(scene):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);id=message_id(scene,tid);expected.add(id);n=self.nodes[id];self.assertEqual(n['text'],rows[tid]['chinese']);self.assertEqual(jp[id]['text'],rows[tid]['japanese']);self.assertEqual(n['source']['line'],line);self.assertEqual(self.score['review_routes'][id]['day'],42)
  self.assertEqual(len(expected),1158);self.assertEqual(len(self.new),1929);self.assertEqual(expected,{n['id'] for n in self.story['nodes'][72730:]})
 def test_old_event_prefix_and_five_boundary_continuations(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY11_FINGERPRINT);self.assertEqual(r['identity_through'],145786);self.assertEqual(len(r['finished_cursors']),5);self.assertIn('chapter28.tomoyo.05078150',self.score['terminal_messages']);self.assertNotIn('chapter28.tomoyo.05078150',r['finished_cursors'])
  self.assertFalse(any(s['kind']=='choice' for s in self.new));self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{'seen1513','seen3513','seen4513','seen6513'})
 def test_monday_calendars_and_authored_hidden_kotomi_date(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),3)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0512','5月12日（周一）','SCLAP07'))
  self.assertFalse(any(s['kind']=='calendar_start' and s['source']['file']=='seen4512.ss' for s in self.new));self.assertTrue(any(s['kind']=='chapter' and s['source']['file']=='seen4512.ss' and s['date']=='5月12日 · 第二十九章' for s in self.new))
 def test_original_additive_white_macro_order_and_timing(self):
  effects=[(i,s) for i,s in enumerate(self.new) if s['kind']=='additive_white' and s['show']];self.assertTrue(effects)
  for i,s in effects:
   self.assertEqual(s['duration_ms'],3000);self.assertEqual(self.new[i+1]['kind'],'wait');self.assertEqual(self.new[i+1]['duration_ms'],3000);self.assertTrue(self.new[i+1]['interruptible'])
   if s['reverse']:self.assertEqual(self.new[i-1]['kind'],'scene');self.assertEqual(self.new[i+2]['show'],False)
   else:self.assertEqual((self.new[i+2]['kind'],self.new[i+2]['resource']),('scene','SIRO'))
  self.assertEqual({s['macro_source']['line'] for _,s in effects},{1005,1016})
 def test_66_anchors_and_25_raw_art_312_voice_bytes_and_two_music_assets(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may12-scope.json');validate_timeline(read('assets/story/timeline.json'),self.story,self.score,meta);old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);self.assertEqual(len(meta['scenes'])-len(old),66)
  arts=read('assets/art/may12/provenance.json')['assets'];self.assertEqual(len(arts),25);self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for r in arts:self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256']);self.assertEqual((BASE/r['output']).read_bytes(),__import__('pathlib').Path(r['generated_source']).read_bytes())
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(voices),312);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
  music={s['resource'] for s in self.new if s['kind']=='music'}-{s['resource'] for s in self.old['steps'] if s['kind']=='music'};self.assertEqual(music,{'BGM05B','BGM05E'})
if __name__=='__main__':unittest.main()
