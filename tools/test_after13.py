"""May5 original choice coverage, closed old endings and canonical new media."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after13 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after13')
class AfterMoveInTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after12-complete-v5.json');c.old_story=read('assets/story/opening-after12-complete-v5.json');c.score=read('assets/direction/opening-after13-complete-v5.json');c.story=read('assets/story/opening-after13-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_223_original_messages_376_events_and_authored_choices(self):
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
  self.assertEqual(len(self.nodes),223);self.assertEqual(len(self.steps),376);self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  choices=[s for s in self.steps if s['kind']=='choice'];self.assertEqual(len(choices),1);self.assertEqual([o['text_id'] for o in choices[0]['options']],[19012390,19012400])
  owner=next(n for n in self.nodes if n['id']=='after-story.19012370');self.assertIsNone(owner['next']);self.assertEqual([c['target'] for c in owner['choices']],['after-story.19012420','after-story.19012620'])
  self.assertEqual(self.score['menu_entries'][-1]['source'],choices[0]['source']);self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps))
 def test_only_the_production_boundary_continues_and_old_menus_unchanged(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0505':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19011010':self.assertEqual(b['next'],'after-story.19011030')
   else:self.assertEqual(a,b)
  self.assertEqual(self.score['menu_entries'][:-1],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19011010':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19011010'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19013300'})
 def test_wednesday_calendar_menu_and_both_branch_navigation(self):
  from export_timeline import validate_timeline
  calendar=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((calendar['id'],calendar['illustration'],calendar['label'],calendar['date_resource']),('B0505','SCLBP02','5月5日（周三）','SCLB0505_ZH'))
  self.assertEqual(self.score['chapter_sections'][CHAPTER_KEY]['calendar'],'B0505')
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after13-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),17)
  ids={r['entry_message'] for r in added};self.assertTrue({'after-story.19012370','after-story.19012420','after-story.19012620'}<=ids)
  entries=[e for e in read('assets/story/checkpoints.json') if e['group']==37 and e['detail']=='After Story · 5月5日'];self.assertEqual({e['node_id'] for e in entries},ids)
 def test_five_raw_new_pngs_twenty_reused_resources_and_57_original_voices(self):
  from PIL import Image
  batch=read('assets/art/after13/provenance.json');self.assertEqual(len(batch['assets']),5)
  self.assertEqual({r['resource'] for r in batch['assets']},{'BG041','BG044','BG044N1','BG090','CGNG17EZ'})
  for r in batch['assets']:
   p=BASE/r['output'];im=Image.open(p);self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertEqual(list(im.size),r['size']);
   if Path(r['generated_source']).exists():self.assertTrue(Path(r['generated_source']).is_symlink());self.assertEqual(Path(r['generated_source']).resolve(),p)
   if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255));self.assertEqual(r['layout_reference'],'CGNG17E')
   else:self.assertAlmostEqual(im.width/im.height,16/9,delta=.003)
   im.close()
  reuse=read('assets/art/after13-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(25,5,20));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected=set()
  for scene,bounds in RANGES.items():
   for _,text in tokens(scene,*bounds):
    if m:=re.search(r'@KOE\(\s*(\d+)',text):expected.add(m[1])
  voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),57);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
