"""May 10 source coverage, its two menus, art/audio and save boundaries only."""
import hashlib,json,re,unittest
from may10 import BASE,NEW_SCENES,MAY09_FINGERPRINT
def read(path):return json.loads((BASE/path).read_text())
def digest(path):return hashlib.sha256((BASE/path).read_bytes()).hexdigest()
class May10Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may09-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']};cls.newnodes=[n for n in cls.story['nodes'] if n['source']['scene'] in NEW_SCENES]
 def test_four_complete_source_scripts_and_official_bilingual_text(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set()
  for scene in NEW_SCENES:
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
   for line,text in tokens(scene):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);ident=message_id(scene,tid);expected.add(ident);n=self.nodes[ident];self.assertEqual(n['text'],rows[tid]['chinese']);self.assertEqual(jp[ident]['text'],rows[tid]['japanese']);self.assertEqual(n['source']['line'],line)
  self.assertEqual(expected,{n['id'] for n in self.newnodes});self.assertEqual(len(expected),1064);self.assertEqual(len(self.new),1966);self.assertTrue(all(self.score['review_routes'][i]['day']==40 for i in expected))
 def test_previous_events_unchanged_and_skipped_nagisa_saves_continue(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  for n in read('assets/story/opening-may09-complete-v5.json')['nodes']:
   for f in ['text','speaker','source','voice','text_size','background','portraits','music_resource','parallel']:self.assertEqual(n.get(f),self.nodes[n['id']].get(f))
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY09_FINGERPRINT);self.assertEqual(r['identity_through'],138601);self.assertEqual(len(r['finished_cursors']),4)
  earlier=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='5f3141aedf064086');self.assertIn('chapter25.nagisa.18136200',earlier['finished_cursors'])
  for ident in ['chapter25.fuko.04084190','chapter25.tomoyo.05066580']:self.assertIn(ident,self.score['terminal_messages']);self.assertNotIn(ident,r['finished_cursors'])
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{'seen2511','seen3511','seen4511','seen6511'})
 def test_saturday_calendar_choices_and_shared_bad_epilogue(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),4)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0510','5月10日（周六）','SCLAP05'))
  menus=[s for s in self.new if s['kind']=='choice'];self.assertEqual([[o['text_id'] for o in s['options']] for s in menus],[[3098820,3098830],[18136520,18136530,18136540]])
  jump=next(s for s in self.new if s['kind']=='goto' and s['source']=={'file':'seen4510.ss','line':268});self.assertLess(jump['target'],138601);self.assertEqual(self.score['steps'][jump['target']]['source']['file'],'seen4999.ss')
  self.assertEqual(len([k for k in self.score['dated_review_routes'] if k.startswith('40:kotomi-bad-epilogue.')]),10)
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==28];self.assertEqual(entries[0]['calendar'],'0510');self.assertTrue({'chapter27.kotomi.03098800','chapter27.kotomi.03098850','chapter27.kotomi.03099040','chapter27.nagisa.18136500','chapter27.nagisa.18136560','chapter27.nagisa.18136740','chapter27.nagisa.18137050'}<={e['node_id'] for e in entries})
 def test_original_gym_curtain_tone_is_not_the_cloudy_lookup(self):
  tone=[s for s in self.new if s['kind']=='assign' and s['variable']=='@キャラ色' and s['value']=={'literal':10}];self.assertEqual([s['source'] for s in tone],[{'file':'seen6510.ss','line':371}])
  shader=(BASE/'src/tone_curves.wgsl').read_text();model=read('reference/model/tone-curves.json');r=next(r for r in model['records'] if r['index']==40)
  for channel in 'rgb':
   values=list(map(int,re.search(rf'const TONE_40_{channel}:.*?\((.*?)\);',shader)[1].replace('u','').split(',')));self.assertEqual(values,r['channels'][channel])
  self.assertIn('if(index==42u)',shader);self.assertIn('10 => 42.',(BASE/'src/ui/stage.rs').read_text())
 def test_timeline_preserves_old_anchors_and_adds_54(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may10-scope.json');tl=read('assets/story/timeline.json');validate_timeline(tl,self.story,self.score,meta)
  old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);added=meta['scenes'][len(old):];self.assertEqual(len(added),54);self.assertEqual({r['script'] for r in added},set(NEW_SCENES));self.assertEqual({r['date'] for r in added},{'0510'});self.assertTrue({n['id'] for n in read('assets/story/timeline-may09-complete-v5.json')['nodes']}<={n['id'] for n in tl['nodes']})
 def test_new_21_raw_images_and_386_original_voices_reuse_old_assets(self):
  manifest=read('assets/art/chapter-provenance.json');scope=read('assets/story/may10-scope.json');old=manifest[:scope['previous_art_count']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_art_canonical_sha256']);new=manifest[len(old):];self.assertEqual(len(new),21)
  for row in new:self.assertEqual(digest(row['output']),row['sha256']);self.assertEqual((BASE/row['output']).read_bytes(),__import__('pathlib').Path(row['generated_source']).read_bytes())
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(voices),386);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for ident in voices:
   path=f'assets/audio/voice-{ident}.ogg';r=audio[path];self.assertEqual(digest(path),r['sha256']);self.assertEqual((BASE/path).read_bytes(),(BASE/r['decoded_source']).read_bytes())
  self.assertFalse(any(s['kind'] in ['sound','ambient','ambient_fade'] for s in self.new));self.assertTrue({s['resource'] for s in self.new if s['kind']=='music'}<={s['resource'] for s in self.old['steps'] if s['kind']=='music'})
if __name__=='__main__':unittest.main()
