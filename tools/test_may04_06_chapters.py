"""Only chapters 21–23 additions and their source/save/navigation interfaces."""
import hashlib,json,re,unittest
from pathlib import Path
from may04_06 import BASE,BASE_SCORE,BASE_STORY,NEW_SCENES,RANGES,MAY03_FINGERPRINT

def read(p):return json.loads((BASE/p).read_text())
def sha(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()
class May04_06Tests(unittest.TestCase):
 @classmethod
 def setUpClass(cls):
  cls.old=read(str(BASE_SCORE.relative_to(BASE)));cls.story=read('assets/story/opening.json');cls.score=read('assets/direction/opening.json');cls.new=cls.score['steps'][len(cls.old['steps']):];cls.ids={s['node_id'] for s in cls.new if s['kind']=='message'}
 def test_all_original_spans_and_official_text(self):
  from compile_chapters import tokens,message_id
  expected=set();nodes={n['id']:n for n in self.story['nodes']};excluded={(x['source']['scene'],x['source']['text_id']) for x in self.score['coverage']['excluded_source_messages']}
  for sc in NEW_SCENES+list(RANGES):
   rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{sc}.json')['dialogue']};lo,hi=RANGES.get(sc,(1,100000))
   for line,text in tokens(sc,lo,hi):
    m=re.search(r'@mes\(\s*(\d+)',text)
    if not m:continue
    tid=int(m[1])
    if (sc,tid) in excluded:continue
    id=message_id(sc,tid);expected.add(id);self.assertEqual(nodes[id]['text'],rows[tid]['chinese'])
  self.assertEqual(expected,self.ids);self.assertEqual(len(expected),6935)
  self.assertEqual(len(self.story['nodes'])-59172,6746);self.assertEqual(len(self.new),12954)
  self.assertEqual(sum(s['kind']=='choice' for s in self.new),13);self.assertEqual(sum(len(s['options']) for s in self.new if s['kind']=='choice'),27)
  self.assertTrue(all(id in self.score['review_routes'] for id in expected))
 def test_old_prefix_shared_nodes_and_finished_dispatch(self):
  for before,after in zip(self.old['steps'],self.score['steps']):
   expected=dict(before)
   if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
   self.assertEqual(expected,after)
  prior={n['id']:n for n in read(str(BASE_STORY.relative_to(BASE)))['nodes']}
  for n in self.story['nodes']:
   if n['id'] not in prior:continue
   for field in ['text','speaker','source','voice','text_size','background','portraits','music_resource']:self.assertEqual(n.get(field),prior[n['id']].get(field))
  rev=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY03_FINGERPRINT);self.assertEqual(len(rev['finished_cursors']),10);self.assertEqual(rev['identity_through'],119956)
  dispatch=self.score['steps'][rev['finished_cursors']['chapter20.tomoyo.05053810']];self.assertEqual(dispatch['kind'],'branch');self.assertEqual(dispatch['left']['variable'],'@シミュレーションしなかった');self.assertLess(rev['finished_cursors']['chapter20.tomoyo.05053810'],119956)
  self.assertNotIn('nagisa-departure.18107590',rev['finished_cursors'])
  earlier=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='f485aeb85a0fbc48')
  self.assertEqual(earlier['finished_cursors']['nagisa-may-departure.18111700'],rev['finished_cursors']['nagisa-may-departure.18111700'])
 def test_date_boundaries_and_hidden_epilogues(self):
  calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),17);self.assertEqual({s['id'] for s in calendars},{'0504','0505','0506'})
  for s in calendars:self.assertEqual(s['illustration'],{'0504':'SCLAP06','0505':'SCLAP07','0506':'SCLAP01'}[s['id']])
  for s in self.new:
   sc=s['source']['file'].removesuffix('.ss')
   if sc in RANGES and s['kind']!='goto':self.assertTrue(RANGES[sc][0]<=s['source']['line']<=RANGES[sc][1])
  self.assertFalse(any(s['kind']=='calendar_start' and s['source']['file'] in ['seen5430.ss','seen4999.ss'] for s in self.new))
  # The three May-7 voting messages are authored inside seen2506, before its
  # jump to the May-8 file; no later file or later-May Nagisa montage is compiled.
  self.assertEqual([n['source']['text_id'] for n in self.story['nodes'] if n['source']['scene']=='seen2506' and 5059460<=n['source']['text_id']<=5059480],[5059460,5059470,5059480])
  self.assertFalse(any(s['source']['file'] in ['seen2507.ss','seen2508.ss'] for s in self.new))
  self.assertEqual(self.score['review_routes']['fantasy.01006080']['day'],35)
  for id in ['kotomi-bad-date.03116690','kotomi-bad-epilogue.03117620']:self.assertIn('35:'+id,self.score['dated_review_routes'])
 def test_timeline_new_groups_and_no_historical_anchor_rewrite(self):
  from export_timeline import validate_timeline
  meta=read('assets/story/timeline-scenes.json');scope=read('assets/story/may04-06-scope.json');timeline=read('assets/story/timeline.json');validate_timeline(timeline,self.story,self.score,meta)
  count=scope['previous_scene_anchors'];canonical=(json.dumps(meta['scenes'][:count],ensure_ascii=False,indent=2)+'\n').encode();self.assertEqual(hashlib.sha256(canonical).hexdigest(),scope['previous_scene_anchors_canonical_sha256']);self.assertEqual(len(meta['scenes'])-count,135)
  self.assertTrue({n['id'] for n in read('assets/story/timeline-may03-complete-v5.json')['nodes']}<={n['id'] for n in timeline['nodes']})
  from export_timeline import build_timeline
  import copy
  duplicate=copy.deepcopy(self.score);duplicate['steps'].append(copy.deepcopy(next(s for s in self.new if s['kind']=='choice' and s['source']['file']=='seen6444.ss')))
  links=read('artifacts/may04-06/result.json')['message_links'];rebuilt=build_timeline(self.story,duplicate,meta,links);self.assertEqual(rebuilt['nodes'],timeline['nodes']);self.assertEqual(rebuilt['links'],timeline['links'])
  entries=read('assets/story/checkpoints.json')
  for group,date in [(22,'0504'),(23,'0505'),(24,'0506')]:
   es=[e for e in entries if e['group']==group];self.assertEqual(es[0]['calendar'],date);self.assertGreater(len(es),25)
 def test_new_art_raw_pngs_canonical_links_and_new_audio_only(self):
  batch=read('assets/art/may04-06/provenance.json');self.assertEqual(len(batch['assets']),93);manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')};oldnames={r['resource'] for r in read('artifacts/may04-06/before-art-manifest.json')}
  from PIL import Image
  for r in batch['assets']:
   self.assertNotIn(r['resource'],oldnames);self.assertEqual(manifest[r['resource']],r);self.assertEqual(sha(r['output']),r['sha256']);self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
   for inp in r['reference_inputs']:
    if inp.get('retained',True):self.assertEqual(sha(inp['path']),inp['sha256'])
    else:self.assertEqual(len(inp['sha256']),64);self.assertIn('superseded',inp['note'])
   with Image.open(BASE/r['output']) as im:
    self.assertEqual(list(im.size),r['size'])
    if r['alpha']:self.assertEqual(im.getchannel('A').getextrema(),(0,255))
    else:self.assertTrue(1.77<im.width/im.height<1.79)
  self.assertFalse(list((BASE/'art-review').rglob('*.png')))
  before={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};added={s['clip_id'] for s in self.new if s['kind']=='voice'}-before;self.assertEqual(len(added),2615);audio={r['output']:r for r in read('assets/audio/provenance.json')}
  for id in added:
   p=f'assets/audio/voice-{id}.ogg';r=audio[p];self.assertEqual(sha(p),r['sha256']);self.assertEqual((BASE/p).read_bytes(),(BASE/r['decoded_source']).read_bytes())
 def test_new_native_effect_parameters_and_foreground_cgs(self):
  shakes=[s for s in self.new if s['kind']=='violin_one_shot'];self.assertEqual(len(shakes),5)
  for s in shakes:
   level=[10,16,24,32,40].index(s['amplitude']);self.assertEqual(s['source_parameters'],[[10,16,24,32,40][level],50,[-4,-6,-10,-13,-16][level],50,22,5]);self.assertEqual((s['duration_ms'],s['decay_ms']),(1100,250))
  for i,s in enumerate(self.new):
   if s['kind']=='fuko_teaser' and s['show']:self.assertEqual(self.new[i+1]['duration_ms'],640);self.assertEqual(self.new[i+2]['kind'],'message_gate')
  stops=[s for s in self.new if s['kind']=='ambient_fade'];self.assertEqual([s['duration_ms'] for s in stops],[100,100])
  fgs={p for s in self.new if s['kind']=='scene' for p in s['portraits']};self.assertTrue({'FGKY03A','FGKY03C'}<=fgs)
  self.assertTrue(any(s['kind']=='fantasy_title' and s['number']==9 for s in self.new))
if __name__=='__main__':unittest.main()
