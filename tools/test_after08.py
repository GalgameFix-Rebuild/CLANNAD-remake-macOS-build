"""The authored April13 transition preserves its source and media state."""
import copy,csv,hashlib,json,re,subprocess,sys,unittest
from pathlib import Path
from after08 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after08')
class AfterApril13Tests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after07-complete-v5.json');c.old_story=read('assets/story/opening-after07-complete-v5.json');c.score=read('assets/direction/opening-after08-complete-v5.json');c.story=read('assets/story/opening-after08-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_complete_original_narration_without_invented_events(self):
  from compile_chapters import tokens,message_id
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if m:expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual(set(expected),{'after-story.19004320'});self.assertEqual(len(self.nodes),1)
  n=self.nodes[0];self.assertEqual(n['source']['line'],1260)
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  self.assertEqual(n['text'],rows[19004320][3] or rows[19004320][2])
  self.assertEqual([s['kind'] for s in self.steps],['chapter','unsupported','message','goto'])
  self.assertEqual(self.steps[1]['classification'],'nonvisual_metadata')
  self.assertEqual(n['background'],'KURO');self.assertEqual(n['portraits'],[]);self.assertEqual(n['music_resource'],'BGM01')
 def test_only_the_previous_production_boundary_continues(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0413':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19004300':self.assertEqual(b['next'],'after-story.19004320')
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19004300':len(self.old['steps'])})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19004300'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19004320'})
 def test_independent_narration_navigation_without_calendar(self):
  from export_timeline import validate_timeline
  self.assertIsNone(self.score['chapter_sections'][CHAPTER_KEY]['calendar'])
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after08-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),1)
  entries=[r for r in read('assets/story/checkpoints.json') if r['node_id']=='after-story.19004320'];self.assertEqual(len(entries),1);self.assertEqual(entries[0]['group'],37);self.assertNotIn('calendar',entries[0])
 def test_no_new_media_and_empty_art_chapter_is_preserved(self):
  scope=read('assets/story/after08-scope.json');old_audio=json.loads(subprocess.check_output(['git','show',scope['previous_git_commit']+':assets/audio/provenance.json']));self.assertEqual(old_audio,read('assets/audio/provenance.json')[:len(old_audio)]);self.assertFalse(any(s['kind'] in ('voice','music','sound','ambient') for s in self.steps))
  self.assertFalse((BASE/'assets/art/after08').exists());self.assertFalse(list((BASE/'art-review').rglob('*.png')))
 def test_local_art_review_catalog_preserves_the_empty_chapter(self):
  review = BASE / 'art-review'
  index = review / 'data.js'
  if not index.is_file() or not (review / 'chapter_catalog.py').is_file():
   self.skipTest('Local artwork review files are unavailable')
  data=json.loads(index.read_text().removeprefix('window.ART_REVIEW_DATA = ').removesuffix(';\n'))
  chapter=next(c for c in data['chapters'] if c['date']==CHAPTER_KEY);self.assertEqual(chapter['resources'],[])
  # Rebuilding the catalog must retain the authored chapter even with zero images.
  sys.path.insert(0,str(review))
  from chapter_catalog import build_chapters
  result={'characters':data['characters']}
  build_chapters(BASE,result,lambda path,*args,**kwargs:{'src':'../'+str(path.relative_to(BASE)),'sha256':'cached'})
  self.assertEqual(next(c for c in result['chapters'] if c['date']==CHAPTER_KEY),chapter)
if __name__=='__main__':unittest.main()
