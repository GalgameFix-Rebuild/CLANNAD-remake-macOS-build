"""Original Sunday missed festival, responsibility and shared corn; existing art reused."""
import copy,csv,json,re,hashlib,unittest
from pathlib import Path
from after31 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after31')
class AfterSundayResponsibilityTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after30-complete-v5.json');c.old_story=read('assets/story/opening-after30-complete-v5.json');c.score=read('assets/direction/opening-after31-complete-v5.json');c.story=read('assets/story/opening-after31-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_all_152_original_messages_and_287_events(self):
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
  self.assertEqual((len(self.nodes),len(self.steps)),(152,287));self.assertEqual(set(expected),{n['id'] for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3] or rows[tid][2])
  boss=[n for n in self.nodes if rows[n['source']['text_id']][1]=='【親方】'];self.assertEqual(len(boss),5);self.assertTrue(all(n['speaker']=='老板' for n in boss))
  self.assertFalse(any(s['kind']=='unsupported' and s['classification']!='nonvisual_metadata' for s in self.steps));self.assertFalse(any(s['kind']=='choice' for s in self.steps))
 def test_previous_boundary_continues_and_old_true_endings_stay_closed(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps']) and a.get('next_scene')!='seen6800:0523':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  boundaries={'after-story.19035820'}
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id'] in boundaries:self.assertEqual(b['next'],'after-story.19035840');self.assertEqual(b['alternatives'],['after-story.19035840'])
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{id:len(self.old['steps']) for id in boundaries})
  self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),boundaries);self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19037350'});self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_sunday_calendar_and_all_new_navigation(self):
  from export_timeline import validate_timeline
  cal=next(s for s in self.steps if s['kind']=='calendar_start');self.assertEqual((cal['id'],cal['illustration'],cal['label'],cal['date_resource']),('B0523','SCLBP06','5月23日（周日）','SCLB0523_ZH'))
  meta=read('assets/story/timeline-scenes.json');tl=read('assets/story/timeline-after31-complete-v5.json');validate_timeline(tl,self.story,self.score,meta);added=[r for r in meta['scenes'] if r['date']==CHAPTER_KEY];self.assertEqual(len(added),31)
  instant=[s for s in self.steps if s['kind']=='scene' and s['effect_id']==20];self.assertEqual(len(instant),1);self.assertEqual((instant[0]['portraits'],instant[0]['duration_ms'],instant[0]['engine_wipe_id']),(['CGNG33E'],0,1));self.assertFalse(any(s['kind']=='shake' for s in self.steps))
  self.assertEqual([s['value']['literal'] for s in self.steps if s['kind']=='assign' and s['variable']=='@キャラ色'],[3,0]);self.assertFalse(any(s['kind'] in ['sound','ambient','flash'] for s in self.steps))
 def test_all_22_art_resources_reused_and_54_original_voices(self):
  import subprocess
  manifest={r['resource']:r for r in json.loads(subprocess.check_output(['git','show',read('assets/story/after31-scope.json')['previous_git_commit']+':assets/art/chapter-provenance.json']))};reuse=read('assets/art/after31-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused']),(22,0,22))
  for r in reuse['resources_list']:self.assertEqual((r['output'],r['sha256']),(manifest[r['resource']]['output'],manifest[r['resource']]['sha256']))
  self.assertFalse((BASE/'assets/art/after31').exists());self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  from compile_chapters import tokens
  expected={m[1] for _,text in tokens('seen6800',*RANGES['seen6800']) if (m:=re.search(r'@KOE\(\s*(\d+)',text))};voices={s['clip_id'] for s in self.steps if s['kind']=='voice'};self.assertEqual(voices,expected);self.assertEqual(len(voices),54);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in voices:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
