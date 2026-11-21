"""May 3 additions and the actual May 2 save/navigation interfaces only."""
import hashlib,json,re,unittest
from collections import Counter
from pathlib import Path
from may03 import BASE,BASE_SCORE,BASE_STORY,NEW_SCENES,MAY02_FINGERPRINT

from chapter_test_fixture import fixture_reader
read = fixture_reader('may03')
def sha(p):return hashlib.sha256((BASE/p).read_bytes()).hexdigest()

class May03Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.old=read(str(BASE_SCORE.relative_to(BASE)));cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json')
        cls.new=cls.score['steps'][len(cls.old['steps']):];cls.ids={s['node_id'] for s in cls.new if s['kind']=='message'}
    def test_original_source_and_official_text(self):
        from compile_chapters import tokens,message_id
        expected=set();nodes={n['id']:n for n in self.story['nodes']}
        for sc in NEW_SCENES+['seen5430']:
            spans=[(1,100000)] if sc!='seen5430' else [(2845,2873),(2937,2955),(2958,3749)]
            rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{sc}.json')['dialogue']}
            for lo,hi in spans:
                for line,text in tokens(sc,lo,hi):
                    m=re.search(r'@mes\(\s*(\d+)',text)
                    if not m:continue
                    ident=int(m[1]);id=message_id(sc,ident);expected.add(id)
                    self.assertEqual(nodes[id]['text'],rows[ident]['chinese'])
        self.assertEqual(expected,self.ids);self.assertEqual(len(expected),2183)
        self.assertTrue(expected<=self.score['review_routes'].keys())
        self.assertEqual(sum(s['kind']=='choice' for s in self.new),12)
        self.assertFalse(any(n.get('placeholder') for n in self.story['nodes'] if n['id'] in self.ids))
    def test_previous_prefix_and_eight_finished_saves(self):
        for before,after in zip(self.old['steps'],self.score['steps']):
            expected=dict(before)
            if before['kind']=='goto' and before['target']==len(self.old['steps']):expected['target']=after['target']
            self.assertEqual(expected,after)
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==MAY02_FINGERPRINT)
        self.assertEqual(revision['identity_through'],115559);self.assertEqual(len(revision['finished_cursors']),8)
        for id in ['chapter17.yukine.08038910','chapter17.yukine.08039150']:
            self.assertEqual(self.score['steps'][revision['finished_cursors'][id]]['kind'],'chapter')
        self.assertEqual(set(revision['finished_cursors']),set(self.old['terminal_messages'])-set(self.score['terminal_messages']))
        previous={n['id']:n for n in read(str(BASE_STORY.relative_to(BASE)))['nodes']}
        for n in self.story['nodes']:
            if n['id'] not in previous:continue
            for field in ['text','speaker','source','background','portraits','music_resource']:self.assertEqual(n.get(field),previous[n['id']].get(field))
    def test_calendars_hidden_day_and_authored_future_stops(self):
        calendars=[s for s in self.new if s['kind']=='calendar_start'];self.assertEqual(len(calendars),5)
        for s in calendars:
            self.assertEqual((s['id'],s['illustration'],s['label']),('0503','SCLAP05','5月3日（周六）'))
            self.assertNotEqual(s['source']['file'],'seen5430.ss')
        for s in self.new:
            if s['source']['file']=='seen5430.ss' and s['kind']!='goto':self.assertTrue(any(lo<=s['source']['line']<=hi for lo,hi in [(2845,2873),(2937,2955),(2958,3749)]))
        ends={s.get('next_scene') for s in self.new if s['kind']=='goto' and s['target']==len(self.score['steps'])}
        self.assertEqual(ends,{'seen1504','seen2504','seen2505','seen3504','seen4504','seen6504','seen5430:0504'})
        self.assertTrue(all(r['day']==33 for id,r in self.score['review_routes'].items() if id in self.ids))
    def test_timeline_and_navigation_preserve_old_ids(self):
        from export_timeline import validate_timeline
        meta=read('assets/story/timeline-scenes.json');timeline=read('assets/story/timeline.json');scope=read('assets/story/may03-scope.json')
        validate_timeline(timeline,self.story,self.score,meta)
        count=scope['previous_scene_anchors'];prefix=(json.dumps(meta['scenes'][:count],ensure_ascii=False,indent=2)+'\n').encode()
        self.assertEqual(hashlib.sha256(prefix).hexdigest(),scope['previous_scene_anchors_canonical_sha256'])
        self.assertEqual(len(meta['scenes'])-count,48);self.assertTrue(all(a['date']=='0503' for a in meta['scenes'][count:]))
        prior=read('assets/story/timeline-may02-complete-v5.json');self.assertTrue({n['id'] for n in prior['nodes']}<={n['id'] for n in timeline['nodes']})
        entries=[e for e in read('assets/story/checkpoints.json') if e['group']==21]
        self.assertEqual(entries[0]['calendar'],'0503');self.assertTrue(all(e['node_id'] in self.ids for e in entries))
        self.assertTrue(any(e['node_id']=='chapter17.yukine.08038920' for e in entries))
    def test_new_art_and_audio_sources_without_duplicate_page_images(self):
        batch=read('assets/art/may03/provenance.json');manifest={r['resource']:r for r in read('assets/art/chapter-provenance.json')}
        self.assertEqual(len(batch['assets']),43)
        for r in batch['assets']:
            self.assertEqual(sha(r['output']),r['sha256']);self.assertEqual(manifest[r['resource']],r)
            self.assertEqual((BASE/r['output']).read_bytes(),Path(r['generated_source']).read_bytes())
            self.assertEqual(Path(r['generated_source']).resolve(),(BASE/r['output']).resolve())
            for ref in r['reference_inputs']:self.assertEqual(sha(ref['path']),ref['sha256'])
        self.assertFalse(list((BASE/'art-review').rglob('*.png')))
        before={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'};voices={s['clip_id'] for s in self.new if s['kind']=='voice'}-before
        audio={r['output']:r for r in read('assets/audio/provenance.json')}
        for id in voices:
            path=f'assets/audio/voice-{id}.ogg';r=audio[path];self.assertEqual(sha(path),r['sha256']);self.assertEqual((BASE/path).read_bytes(),(BASE/r['decoded_source']).read_bytes())
        for s in self.new:
            if s['kind'] in ['sound','ambient']:self.assertTrue((BASE/f"assets/audio/effect-{s['resource']}.wav").is_file())
    def test_death_title_and_botan_loop_have_real_timing_and_input(self):
        for i,s in enumerate(self.new):
            if s['kind']=='death_title' and s['show']:
                self.assertEqual([x['duration_ms'] for x in self.new[i+1:i+3]],[260,260]);self.assertEqual(self.new[i+3]['kind'],'message_gate')
        self.assertEqual(sum(s['kind']=='death_title' and s['show'] for s in self.new),2)
        hops=[s for s in self.new if s['kind']=='botan' and s['gan_set']==2];self.assertEqual(len(hops),2);self.assertTrue(all(s['looping'] and s['macro_source']['entry']==2 for s in hops))

if __name__=='__main__':unittest.main()
