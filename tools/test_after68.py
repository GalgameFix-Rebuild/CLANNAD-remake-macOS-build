"""Incremental source captions, EC and first childrearing years."""
import copy,csv,json,re,hashlib,unittest,subprocess
from pathlib import Path
from after68 import BASE,RANGES,PREVIOUS_FINGERPRINT,CHAPTER_KEY
from chapter_test_fixture import fixture_reader
read=fixture_reader('after68')
class AfterLostYearsTests(unittest.TestCase):
 @classmethod
 def setUpClass(c):
  c.old=read('assets/direction/opening-after67-complete-v5.json');c.old_story=read('assets/story/opening-after67-complete-v5.json');c.score=read('assets/direction/opening-after68-complete-v5.json');c.story=read('assets/story/opening-after68-complete-v5.json');c.steps=c.score['steps'][len(c.old['steps']):];c.nodes=c.story['nodes'][len(c.old_story['nodes']):]
 def test_49_original_messages_157_events_four_voices_and_exact_ec(self):
  from compile_chapters import tokens,message_id
  rows={}
  for p in (BASE/'reference/original/localization').glob('text*.csv'):
   with p.open(encoding='utf-8-sig')as f:
    for row in csv.reader(f):
     if len(row)>=5 and row[-1].isdigit():rows[int(row[-1])]=row
  expected={};voices=set()
  for scene,bounds in RANGES.items():
   for line,text in tokens(scene,*bounds):
    if m:=re.search(r'@mes\(\s*(\d+)',text):expected[message_id(scene,int(m[1]))]=(line,int(m[1]))
    if m:=re.search(r'@KOE\(\s*(\d+)',text):voices.add(m[1])
  self.assertEqual((len(self.nodes),len(self.steps)),(49,157));self.assertEqual(set(expected),{n['id']for n in self.nodes})
  for n in self.nodes:
   line,tid=expected[n['id']];self.assertEqual(n['source']['line'],line);self.assertEqual(n['text'],rows[tid][3]or rows[tid][2]);self.assertTrue(n['id'].startswith('after-story.'))
  self.assertEqual({x['clip_id']for x in self.steps if x['kind']=='voice'},voices);self.assertEqual(voices,{'680200020','680200040','680200060','680200080'});self.assertNotIn('680200000',voices)
  self.assertFalse(any(x['kind']in['choice','call','return','light_gain','sound','ambient','assign']for x in self.steps));self.assertEqual([x['resource']for x in self.steps if x['kind']=='music'],['BGM01']);self.assertEqual([x['duration_ms']for x in self.steps if x['kind']=='music_fade'],[6000])
  metadata=[x for x in self.steps if x['kind']=='unsupported'];self.assertEqual(len(metadata),27);self.assertTrue(all(x['classification']=='nonvisual_metadata'for x in metadata));self.assertTrue(next(x for x in metadata if x['command']=='SAVEPOINT')['creates_savepoint'])
  ec=[x for x in self.steps if x['source']=={'file':'seen6801.ss','line':5231}];self.assertEqual([x['duration_ms']for x in ec if x['kind']=='wait'],[800,2548,4000,1620,1000,1000]);self.assertEqual([x['resource']for x in ec if x['kind']=='graphic_caption'],['NAGISA_EC_INTRO','NAGISA_EC']);self.assertEqual([x['duration_ms']for x in ec if x['kind']=='caption_clear'],[1620]);self.assertEqual([x['duration_ms']for x in ec if x['kind']=='scene'],[3000]);self.assertEqual(next(x for x in self.steps if x['source']=={'file':'seen6801.ss','line':5235})['kind'],'goto')
  byid={n['id']:n for n in self.nodes}
  for tid,bg,portraits in [('19104210','BG048Y',[]),('19104300','BG080',[]),('19104380','BG044D',['CGSN10']),('19104410','BG044D',[]),('19104480','BG044D',['CGSN22']),('19104510','BG044D',['CGSN10']),('19104580','BG084',[]),('19104690','BG049',[]),('19104700','BG180',[])]:self.assertEqual((byid['after-story.'+tid]['background'],byid['after-story.'+tid]['portraits']),(bg,portraits))
  self.assertEqual(self.steps[-1]['next_scene'],'seen6802:after-lost-years');self.assertEqual([x['resource']for x in self.steps[-3:]if x['kind']=='prepare_scene'],['KURO']);self.assertEqual(self.steps[-2]['duration_ms'],1000)
 def test_prior_source_prefix_and_finished_boundary_continue(self):
  for a,b in zip(self.old['steps'],self.score['steps']):
   expected=copy.deepcopy(a)
   for key in ['target','false_target']:
    if a.get(key)==len(self.old['steps'])and a.get('next_scene')!='seen6801:after-hill-farewell':expected[key]=len(self.score['steps'])
   self.assertEqual(expected,b)
  for a,b in zip(self.old_story['nodes'],self.story['nodes']):
   if a['id']=='after-story.19104180':self.assertEqual(b['next'],'after-story.19104210');self.assertEqual({k:v for k,v in a.items()if k not in['next','alternatives']},{k:v for k,v in b.items()if k not in['next','alternatives']})
   else:self.assertEqual(a,b)
  rev=next(r for r in self.score['compatible_revisions']if r['fingerprint']==PREVIOUS_FINGERPRINT);self.assertEqual(rev['finished_cursors'],{'after-story.19104180':len(self.old['steps'])});self.assertEqual(set(self.old['terminal_messages'])-set(self.score['terminal_messages']),{'after-story.19104180'});self.assertEqual(set(self.score['terminal_messages'])-set(self.old['terminal_messages']),{'after-story.19104700'});self.assertIn('after-story.19055830',self.score['terminal_messages']);self.assertIn('after-story.19103550',self.score['terminal_messages'])
  for id,route in self.old['review_routes'].items():self.assertEqual(self.score['review_routes'][id],route)
  self.assertEqual(self.score['menu_entries'],self.old['menu_entries']);self.assertEqual(self.score['menu_links'],self.old['menu_links'])
 def test_real_prefixes_undated_navigation_and_exact_localized_native_cards(self):
  self.assertNotIn('calendar',self.score['chapter_sections'][CHAPTER_KEY]);self.assertFalse(any(x['kind'].startswith('calendar')for x in self.steps));w=read('assets/direction/after44-prefix-witnesses.json');self.assertFalse(w['synthetic']);self.assertFalse(w['normal_progress_granted']);self.assertEqual(len(w['witnesses']),34);self.assertFalse((BASE/'assets/direction/after68-prefix-witnesses.json').exists())
  from export_timeline import validate_timeline
  validate_timeline(read('assets/story/timeline-after68-complete-v5.json'),self.story,self.score,read('assets/story/timeline-scenes.json'));self.assertEqual(len([s for s in read('assets/story/timeline-scenes.json')['scenes']if s['date']==CHAPTER_KEY]),25)
  cards=read('assets/story/native-captions.json');old=json.loads(subprocess.check_output(['git','show','HEAD:assets/story/native-captions.json']));self.assertEqual({k:cards[k]for k in old},old);records=read('assets/story/after68-captions.json')['captions'];self.assertEqual(len(records),8)
  with(BASE/'reference/original/localization/text20.dbs.csv').open(encoding='utf-8-sig')as f:db={int(r[-1]):r for r in csv.reader(f)if len(r)>=5 and r[-1].isdigit()}
  for r in records:
   card=cards[r['resource']];row=db[r['source_text_id']];self.assertEqual((card['chinese'],card['japanese']),(row[3],row[2]));self.assertEqual(card['color'],[0,0,0]if r['resource']=='FGMS42'else[255,255,255])
  self.assertEqual(set(cards)-set(old),{r['resource']for r in records}|{'NAGISA_EC_INTRO','NAGISA_EC'})
 def test_one_raw_background_seven_direct_reuses_and_only_new_voice_bytes(self):
  from PIL import Image
  rows=read('assets/art/after68/provenance.json')['assets'];self.assertEqual(len(rows),1);r=rows[0];self.assertEqual(r['resource'],'BG044D');p=BASE/r['output'];self.assertEqual(hashlib.sha256(p.read_bytes()).hexdigest(),r['sha256']);self.assertFalse(r['alpha']);self.assertTrue(r['raw_generated_png_preserved'])
  with Image.open(p)as im:self.assertEqual(list(im.size),r['size']);self.assertAlmostEqual(im.width/im.height,16/9,delta=.005)
  raw=Path(r['generated_source'])
  if raw.exists():self.assertTrue(raw.is_symlink());self.assertEqual(raw.resolve(),p)
  reuse=read('assets/art/after68-reuse.json');self.assertEqual((reuse['resources'],reuse['new'],reuse['reused'],reuse['new_physical_pngs']),(8,1,7,1));self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  for row in reuse['resources_list']:self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
  audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in {x['clip_id']for x in self.steps if x['kind']=='voice'}:
   p=f'assets/audio/voice-{id}.ogg';self.assertEqual((BASE/p).read_bytes(),(BASE/audio[p]['decoded_source']).read_bytes())
if __name__=='__main__':unittest.main()
