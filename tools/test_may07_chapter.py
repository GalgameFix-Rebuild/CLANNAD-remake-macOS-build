"""Only May 7 additions and the affected save/navigation interfaces."""
import hashlib,json,re,unittest
from pathlib import Path
from may07 import BASE,NEW_SCENES,MAY06_FINGERPRINT
from chapter_test_fixture import fixture_reader
read = fixture_reader('may07')
def sha(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()
class May07Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may06-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']};cls.newnodes=[n for n in cls.story['nodes'] if n['source']['scene'] in NEW_SCENES]
 def test_five_complete_original_scripts_and_official_bilingual_text(self):
  from compile_chapters import tokens,message_id
  japanese=read('assets/story/japanese.json')['messages'];expected=set()
  for scene in NEW_SCENES:
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
   for line,text in tokens(scene):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);id=message_id(scene,tid);expected.add(id)
    self.assertEqual(self.nodes[id]['text'],rows[tid]['chinese']);self.assertEqual(japanese[id]['text'],rows[tid]['japanese']);self.assertEqual(self.nodes[id]['source']['line'],line)
  self.assertEqual(expected,{n['id'] for n in self.newnodes});self.assertEqual(len(expected),1017);self.assertEqual(len(self.new),1890)
  self.assertEqual({s['source']['file'] for s in self.new},{x+'.ss' for x in NEW_SCENES})
  self.assertTrue(all(self.score['review_routes'][id]['day']==37 for id in expected))
 def test_old_prefix_and_six_finished_save_mappings(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  oldnodes=read('assets/story/opening-may06-complete-v5.json')['nodes']
  for old in oldnodes:
   for field in ['text','speaker','source','voice','text_size','background','portraits','music_resource']:self.assertEqual(old.get(field),self.nodes[old['id']].get(field))
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY06_FINGERPRINT)
  self.assertEqual(r['identity_through'],132910);self.assertEqual(len(r['finished_cursors']),6)
  for id in ['chapter23.tomoyo.05059480','chapter23.tomoyo.05063210']:
   self.assertIn(id,self.score['terminal_messages']);self.assertNotIn(id,r['finished_cursors'])
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{f'seen{r}508' for r in [1,2,3,4,6]})
 def test_calendar_choice_and_day_navigation(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),5)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0507','5月7日（周三）','SCLAP02'))
  menus=[s for s in self.new if s['kind']=='choice'];self.assertEqual(len(menus),1);self.assertEqual([o['text'] for o in menus[0]['options']],['冲出去','转身离开'])
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==25];self.assertEqual(len(entries),33);self.assertEqual(entries[0]['calendar'],'0507')
  self.assertTrue(any(e['node_id']=='chapter24.ryou.02081740' for e in entries))
 def test_timeline_prefix_and_new_source_anchors(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may07-scope.json');timeline=read('assets/story/timeline.json');validate_timeline(timeline,self.story,self.score,meta)
  old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256'])
  added=meta['scenes'][len(old):];self.assertEqual(len(added),29);self.assertEqual({s['script'] for s in added},set(NEW_SCENES));self.assertEqual({s['date'] for s in added},{'0507'})
  self.assertTrue({n['id'] for n in read('assets/story/timeline-may06-complete-v5.json')['nodes']}<={n['id'] for n in timeline['nodes']})
 def test_two_new_pngs_and_no_page_or_generator_copies(self):
  from PIL import Image
  batch=read('assets/art/may07/provenance.json')['assets'];manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')};self.assertEqual({r['resource'] for r in batch},{'BG029','CGKY30A'})
  for r in batch:
   self.assertEqual(manifest[r['resource']],r);self.assertEqual(sha(r['output']),r['sha256']);self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
   for inp in r['reference_inputs']:self.assertEqual(sha(inp['path']),inp['sha256'])
   with Image.open(BASE/r['output']) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertTrue(1.77<im.width/im.height<1.79)
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
 def test_only_new_audio_and_two_effect_only_hit_voices(self):
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};new={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(new),368)
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in new:
   p=f'assets/audio/voice-{id}.ogg';r=audio[p];self.assertEqual(sha(p),r['sha256']);self.assertEqual((BASE/p).read_bytes(),(BASE/r['decoded_source']).read_bytes())
  effects=[s for s in self.new if s.get('effect_only')];self.assertEqual({s['clip_id'] for s in effects},{'250700260','250700740'});self.assertTrue(all(s['kind']=='voice' for s in effects));self.assertIsNone(self.nodes['chapter24.tomoyo.05064970']['voice'])
if __name__=='__main__':unittest.main()
