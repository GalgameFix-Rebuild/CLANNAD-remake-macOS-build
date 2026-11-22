"""Original Thursday new tools, independent work and belonging under the blue sky."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after28 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after28')
class AfterThursdayToolsTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after27-complete-v5.json');c.old_story=read('assets/story/opening-after27-complete-v5.json');c.score=read('assets/direction/opening-after28-complete-v5.json');c.story=read('assets/story/opening-after28-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_97_original_messages_and_176_events(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig') as f:
    for r in csv.reader(f):
     if len(r)>=5 and r[-1].isdigit():rows[int(r[-1])]=r
  expected={}
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
  self.assertEqual((len(self.nodes),len(self.steps)),(97,176));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  names=read('reference/original/catalog/name-translations.json');counts={}
  for n in self.nodes:
   original=rows[n['source']['text_id']][1].strip('【】')
   if original in ['親方','作業員','ジョニー']:
    self.assertEqual(n['speaker'],names[original]);counts[n['speaker']]=counts.get(n['speaker'],0)+1
  self.assertEqual(counts,{'老板':1,'施工员':4,'乔尼':2})
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps));self.assertFalse(any(s['kind']=='choice' for s in self.steps))
 def test_previous_boundary_continues_and_old_true_endings_stay_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0520':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  boundaries={'after-story.19033510'}
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id'] in boundaries:self.assertEqual(b['next'],'after-story.19033530');self.assertEqual(b['alternatives'],['after-story.19033530'])
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps']) for id in boundaries})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19034490'});self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_thursday_calendar_and_all_new_navigation(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0520','SCLBP03','5月20日（周四）','SCLB0520_ZH'))
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@日付表示'],[1,0])
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after28-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),22)
 def test_all_eleven_art_resources_reused_and_27_original_voices(self):
  import subprocess
  manifest={r['resource']:r for r in json.loads(subprocess.check_output(['git','show',read('assets/story/after28-scope.json')['previous_git_commit']+':assets/art/chapter-provenance.json']))};reuse=read('assets/art/after28-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(11,0,11))
  for r in reuse['resources_list']:self.assertEqual((r['output'],r['sha256']),(manifest[r['resource']]['output'],manifest[r['resource']]['sha256']))
  self.assertFalse((BASE/'assets/art/after28').exists());self.assertFalse(list((BASE/'art-review').rglob('*.png')));self.assertFalse(any(s['kind'] in ['ambient','flash'] for s in self.steps));sounds=[s for s in self.steps if s['kind']=='sound'];self.assertEqual(len(sounds),1);self.assertEqual((sounds[0]['resource'],sounds[0]['channel'],sounds[0]['resumable']),('ENGINE',0,True));self.assertTrue(any(s['kind']=='ambient_fade' and s['duration_ms']==100 for s in self.steps))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),27);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
