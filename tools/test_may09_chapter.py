"""Only May 9 additions and affected save, date and resource interfaces."""
import csv,hashlib,json,re,unittest
from pathlib import Path
from may09 import BASE,NEW_SCENES,MAY08_FINGERPRINT
from chapter_test_fixture import fixture_reader, previous_art
read = fixture_reader('may09')
def sha(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()
class May09Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read('assets/direction/opening-may08-complete-v5.json');cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.nodes={n['id']:n for n in cls.story['nodes']};cls.newnodes=[n for n in cls.story['nodes'] if n['source']['scene'] in NEW_SCENES]
 def test_three_complete_scripts_bilingual_text_and_parallel_parts(self):
  from compile_chapters import tokens,message_id
  jp=read('assets/story/japanese.json')['messages'];expected=set()
  for scene in NEW_SCENES:
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
   for line,text in tokens(scene):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1]);ident=message_id(scene,tid);expected.add(ident);self.assertEqual(self.nodes[ident]['text'],rows[tid]['chinese']);self.assertEqual(jp[ident]['text'],rows[tid]['japanese']);self.assertEqual(self.nodes[ident]['source']['line'],line)
  ident='chapter26.ryou.02088290';expected.add(ident);n=self.nodes[ident];self.assertEqual(n['speaker'],'杏 / 朋也');self.assertEqual(len(n['parallel']),2)
  rows={}
  for path in (BASE/'reference/original/localization').glob('text02*csv'):
   with path.open(encoding='utf-8-sig') as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1] in ['2088290','2088300']:rows[int(row[-1])]=row
  self.assertEqual(set(rows),{2088290,2088300})
  for part in n['parallel']:self.assertEqual(part['text'],rows[part['source']['text_id']][3] or rows[part['source']['text_id']][2])
  self.assertEqual(n['text'],'　　'.join(p['text'] for p in n['parallel']));self.assertEqual(jp[ident]['text'],'　　'.join(rows[p['source']['text_id']][2] for p in n['parallel']))
  self.assertEqual(expected,{n['id'] for n in self.newnodes});self.assertEqual(len(expected),647);self.assertEqual(len(self.new),1190);self.assertTrue(all(self.score['review_routes'][i]['day']==39 for i in expected))
 def test_old_prefix_three_continuations_and_three_closed_paths(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  for old in read('assets/story/opening-may08-complete-v5.json')['nodes']:
   for field in ['text','speaker','source','voice','text_size','background','portraits','music_resource','parallel']:self.assertEqual(old.get(field),self.nodes[old['id']].get(field))
  r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY08_FINGERPRINT);self.assertEqual(r['identity_through'],137411);self.assertEqual(len(r['finished_cursors']),3)
  for ident in ['chapter25.fuko.04084190','chapter25.nagisa.18136200','chapter25.tomoyo.05066580']:self.assertIn(ident,self.score['terminal_messages']);self.assertNotIn(ident,r['finished_cursors'])
  self.assertEqual({s['next_scene'] for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])},{'seen2510','seen3510','seen4510'})
 def test_friday_calendar_no_new_menu_and_navigation(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),3)
  for s in calendars:self.assertEqual((s['id'],s['label'],s['illustration']),('0509','5月9日（周五）','SCLAP04'))
  self.assertFalse(any(s['kind']=='choice' for s in self.new));entries=[e for e in read('assets/story/checkpoints.json') if e['group']==27];self.assertEqual(len(entries),37);self.assertEqual(entries[0]['calendar'],'0509');self.assertTrue(any(e['node_id']=='chapter26.ryou.02088290' for e in entries))
  self.assertEqual(self.nodes['chapter26.ryou.02086250']['text_size'],33.75);self.assertEqual(self.nodes['chapter26.ryou.02086260']['text_size'],27)
  schedule=[s for s in self.new if s['kind']=='portrait_schedule'];self.assertEqual(len(schedule),1);self.assertEqual((schedule[0]['resource'],schedule[0]['delay_ms'],schedule[0]['duration_ms']),('CGKY20',710,300))
 def test_timeline_old_ids_and_36_new_source_anchors(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may09-scope.json');tl=read('assets/story/timeline.json');validate_timeline(tl,self.story,self.score,meta)
  old=meta['scenes'][:scope['previous_scene_anchors']];self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);added=meta['scenes'][len(old):];self.assertEqual(len(added),36);self.assertEqual({r['script'] for r in added},set(NEW_SCENES));self.assertEqual({r['date'] for r in added},{'0509'})
  self.assertTrue({n['id'] for n in read('assets/story/timeline-may08-complete-v5.json')['nodes']}<={n['id'] for n in tl['nodes']})
 def test_all_art_reuses_unchanged_manifest_and_paths(self):
  manifest=read('assets/art/chapter-provenance.json');scope=read('assets/story/may09-scope.json');manifest=previous_art(scope);self.assertEqual(len(manifest),scope['previous_art_count']);self.assertEqual(hashlib.sha256((json.dumps(manifest,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_art_canonical_sha256']);known={r['resource'] for r in manifest}
  resources={r for n in self.newnodes for r in [n['background'],*n.get('portraits',[])] if r not in ['KURO','SIRO','AKA']};resources|={s['resource'] for s in self.new if s['kind']=='portrait_schedule'};self.assertTrue(resources<=known,resources-known);self.assertFalse(list((BASE/'art-review').rglob('*.png')));self.assertFalse(list((BASE/'assets/art/may09').glob('*.png')))
 def test_only_212_new_original_voices_no_new_music_or_effects(self):
  prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};new={s['clip_id'] for s in self.new if s['kind']=='voice'}-prior;self.assertEqual(len(new),212);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for ident in new:
   path=f'assets/audio/voice-{ident}.ogg';r=audio[path];self.assertEqual(sha(path),r['sha256']);self.assertEqual((BASE/path).read_bytes(),(BASE/r['decoded_source']).read_bytes())
  self.assertFalse(any(s['kind'] in ['sound','ambient','ambient_fade'] for s in self.new));self.assertTrue({s['resource'] for s in self.new if s['kind']=='music'}<={s['resource'] for s in self.old['steps'] if s['kind']=='music'})
if __name__=='__main__':unittest.main()
