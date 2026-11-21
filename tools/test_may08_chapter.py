"""Only May 8 additions and the affected save/navigation interfaces."""
import hashlib,json,re,unittest
from pathlib import Path
from may08 import BASE,NEW_SCENES,MAY07_FINGERPRINT
from chapter_test_fixture import fixture_reader
read = fixture_reader('may08')
def sha(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()
class May08Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may07-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']};cls.newnodes=[n for n in cls.story['nodes'] if n['source']['scene'] in NEW_SCENES]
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
  self.assertEqual(expected,{n['id'] for n in self.newnodes});self.assertEqual(len(expected),1528);self.assertEqual(len(self.new),2611)
  self.assertEqual({s['source']['file'] for s in self.new},{x+'.ss' for x in NEW_SCENES})
  self.assertTrue(all(self.score['review_routes'][id]['day']==38 for id in expected))
 def test_old_prefix_and_seven_finished_save_mappings(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  oldnodes=read('assets/story/opening-may07-complete-v5.json')['nodes']
  for old in oldnodes:
   for field in ['text','speaker','source','voice','text_size','background','portraits','music_resource']:self.assertEqual(old.get(field),self.nodes[old['id']].get(field))
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY07_FINGERPRINT)
  self.assertEqual(r['identity_through'],134800);self.assertEqual(len(r['finished_cursors']),7)
  for id in ['chapter23.tomoyo.05059480','chapter23.tomoyo.05063210']:
   self.assertIn(id,r['finished_cursors'])
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{s for s in ['seen1511','seen2509','seen3509','seen4509','seen6510','seen2508:ending']})
 def test_calendar_choice_and_day_navigation(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),5)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0508','5月8日（周四）','SCLAP03'))
  menus=[s for s in self.new if s['kind']=='choice'];self.assertEqual(len(menus),1);self.assertEqual([o['text'] for o in menus[0]['options']],['为什么要这么问？','也不知算不算是在交往…'])
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==26];self.assertEqual(len(entries),59);self.assertEqual(entries[0]['calendar'],'0508')
  self.assertTrue(any(e['node_id']=='chapter25.kotomi.03087270' for e in entries))
 def test_timeline_prefix_and_new_source_anchors(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may08-scope.json');timeline=read('assets/story/timeline.json');validate_timeline(timeline,self.story,self.score,meta)
  old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256'])
  added=meta['scenes'][len(old):];self.assertEqual(len(added),55);self.assertEqual({s['script'] for s in added},set(NEW_SCENES));self.assertEqual({s['date'] for s in added},{'0508'})
  self.assertTrue({n['id'] for n in read('assets/story/timeline-may07-complete-v5.json')['nodes']}<={n['id'] for n in timeline['nodes']})
 def test_twelve_new_pngs_and_no_page_or_generator_copies(self):
  from PIL import Image
  batch=read('assets/art/may08/provenance.json')['assets'];manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')};self.assertEqual({r['resource'] for r in batch},{'BG050Y','BG051A','BG051K','BG084S','CGTM10G','CGTM10GH','CGTM11G','CGTM16G','CGTM18G','CGTM22G','FGKT05','FGTM03A'})
  for r in batch:
   self.assertEqual(manifest[r['resource']],r);self.assertEqual(sha(r['output']),r['sha256']);self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
   for inp in r['reference_inputs']:self.assertEqual(sha(inp['path']),inp['sha256'])
   with Image.open(BASE/r['output']) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertTrue(1.77<im.width/im.height<1.79)
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
 def test_only_new_audio_and_authored_pcm_channels(self):
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};new={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(new),512)
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in new:
   p=f'assets/audio/voice-{id}.ogg';r=audio[p];self.assertEqual(sha(p),r['sha256']);self.assertEqual((BASE/p).read_bytes(),(BASE/r['decoded_source']).read_bytes())
  knock=[s for s in self.new if s['kind']=='sound' and s['resource']=='KNOCK'];self.assertEqual(len(knock),1);self.assertTrue(knock[0]['resumable']);self.assertEqual(knock[0]['channel'],1)
  rings=[s for s in self.new if s['kind']=='ambient' and s['resource']=='RING'];self.assertEqual(len(rings),2);self.assertTrue(all(s['channel']==0 for s in rings))
  stops=[s for s in self.new if s['kind']=='ambient_fade'];self.assertEqual([(s['channel'],s['duration_ms']) for s in stops],[(1,2000),(0,100),(0,100)])
  self.assertTrue((BASE/'assets/audio/effect-FOOTSTEP.wav').is_symlink());self.assertEqual((BASE/'assets/audio/effect-FOOTSTEP.wav').resolve(),(BASE/'assets/audio/footstep.wav').resolve())
if __name__=='__main__':unittest.main()
