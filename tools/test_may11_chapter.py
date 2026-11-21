"""May11 additions and the directly affected continuation interfaces only."""
import hashlib,json,re,unittest
from may11 import BASE,NEW_SCENES,RANGES,MAY10_FINGERPRINT

from chapter_test_fixture import fixture_reader
read = fixture_reader('may11')
def digest(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()
class May11Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may10-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']}
 def test_five_scripts_and_fantasy_x_have_exact_official_bilingual_text(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set();counts={}
  for scene in NEW_SCENES+list(RANGES):
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']};first,last=RANGES.get(scene,(1,100000));found=set()
   for line,text in tokens(scene):
    if not first<=line<=last:continue
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);ident=message_id(scene,tid);found.add(ident);n=self.nodes[ident];self.assertEqual(n['text'],rows[tid]['chinese']);self.assertEqual(jp[ident]['text'],rows[tid]['japanese']);self.assertEqual(n['source']['line'],line);self.assertEqual(self.score['review_routes'][ident]['day'],41)
   counts[scene]=len(found);expected|=found
  self.assertEqual(counts,dict(zip(NEW_SCENES+["seen6900"],[716,649,252,387,460,92])));self.assertEqual(len(expected),2556);self.assertEqual(len(self.new),5219)
 def test_immutable_event_prefix_and_three_generations_of_boundary_saves(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  for n in read('assets/story/opening-may10-complete-v5.json')['nodes']:
   for f in ['text','speaker','source','voice','text_size','background','portraits','music_resource','parallel']:self.assertEqual(n.get(f),self.nodes[n['id']].get(f))
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY10_FINGERPRINT);self.assertEqual(r['identity_through'],140567);self.assertEqual(len(r['finished_cursors']),5)
  for fp in ['5f3141aedf064086','e29bd1f1f7331744']:
   r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==fp);self.assertIn('chapter25.fuko.04084190',r['finished_cursors'])
  self.assertIn('chapter25.tomoyo.05066580',self.score['terminal_messages']);self.assertNotIn('chapter25.fuko.04084190',self.score['terminal_messages'])
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{'seen1512','seen2513','seen3512','seen4512','seen6512','seen6511:ending'})
 def test_sunday_seven_menus_and_shared_epilogue(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),5)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0511','5月11日（周日）','SCLAP06'))
  menus=[s for s in self.new if s['kind']=='choice'];self.assertEqual([[o['text_id'] for o in s['options']] for s in menus],[[4084490,4084500],[5072950,5072960],[5075610,5075620],[3100990,3101000],[3102550,3102560],[18140580,18140590],[18143540,18143550]])
  self.assertEqual(len([k for k in self.score['dated_review_routes'] if k.startswith('41:kotomi-bad-epilogue.')]),10)
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==29];self.assertEqual(entries[0]['calendar'],'0511')
  owners={e['owner'] for e in self.score['menu_entries'] if e['source']['file'] in {s+'.ss' for s in NEW_SCENES}};self.assertEqual(len(owners),7);self.assertTrue(owners<={e['node_id'] for e in entries})
 def test_fantasy_x_is_called_bounded_and_returns_after_timed_last_line(self):
  ss=[s for s in self.new if s['source']['file']=='seen6900.ss'];self.assertTrue(all(1140<=s['source']['line']<=1293 for s in ss));self.assertFalse(any(s['kind']=='fantasy_title' for s in ss))
  i=next(i for i,s in enumerate(ss) if s.get('node_id')=='fantasy.01007880');self.assertFalse(ss[i]['wait_for_input']);self.assertEqual((ss[i+1]['kind'],ss[i+1]['duration_ms'],ss[i+1]['interruptible']),('wait',3000,False));self.assertEqual(ss[-1]['kind'],'return')
  self.assertTrue(any(s['kind']=='call' and s.get('scene_file')=='seen6900' for s in self.new) or any(s['kind']=='call' and self.score['steps'][s['target']]['source']['file']=='seen6900.ss' for s in self.new))
 def test_conditional_names_combo_b2_and_inline_pcm_order(self):
  self.assertTrue(any(s['kind']=='assign' and s.get('variable')=='@呼称＿早苗→朋也＿朋也さん' for s in self.new))
  sound=next(i for i,s in enumerate(self.new) if s['kind']=='sound' and s['resource']=='HOWACHA');self.assertEqual(self.new[sound+1]['node_id'],'chapter28.tomoyo.05073900');self.assertTrue(self.new[sound]['resumable'])
  self.assertTrue(any(s['kind']=='ambient_fade' and s['source']=={'file':'seen2511.ss','line':1038} and s['duration_ms']==100 for s in self.new));self.assertTrue(any(s['kind']=='ambient' and s['resource']=='MUSHI' and s['fade_ms']==3000 for s in self.new))
  self.assertTrue(any(s['kind']=='combo' and s.get('macro_source',{}).get('entry')==19 and s['action']=='special_b' for s in self.new))
  row=self.score['review_routes']['chapter28.tomoyo.05073900'];self.assertEqual(row['initial_flags'].get('@幸村シナリオをクリアした'),1)
  src=(BASE/'tools/may11.py').read_text();self.assertIn('authored-lunch-boundary',src);self.assertIn("prefix[:-1]==route['choices'][:len(prefix)-1]",src)
 def test_121_new_anchors_preserve_the_old_timeline(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may11-scope.json');tl=read('assets/story/timeline.json');validate_timeline(tl,self.story,self.score,meta)
  old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);new=meta['scenes'][len(old):];self.assertEqual(len(new),121);self.assertEqual({r['script'] for r in new},set(NEW_SCENES+list(RANGES)));self.assertEqual({r['date'] for r in new},{'0511'})
 def test_new_30_raw_art_and_921_original_voices_share_canonical_files(self):
  new=read('assets/art/may11/provenance.json')['assets'];self.assertEqual(len(new),30);self.assertEqual(len({r['resource'] for r in new}),30)
  for row in new:self.assertEqual(digest(row['output']),row['sha256']);self.assertEqual((BASE/row['output']).read_bytes(),__import__('pathlib').Path(row['generated_source']).read_bytes())
  self.assertFalse(list((BASE/'art-review').rglob('*.png')));manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')}
  for r in new:self.assertEqual(manifest[r['resource']],r)
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(voices),921);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for ident in voices:
   path=f'assets/audio/voice-{ident}.ogg';r=audio[path];self.assertEqual(digest(path),r['sha256']);self.assertEqual((BASE/path).read_bytes(),(BASE/r['decoded_source']).read_bytes())
  self.assertTrue({s['resource'] for s in self.new if s['kind']=='music'}<={s['resource'] for s in self.old['steps'] if s['kind']=='music'})
if __name__=='__main__':unittest.main()
