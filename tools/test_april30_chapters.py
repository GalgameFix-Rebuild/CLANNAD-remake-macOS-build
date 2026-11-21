"""Check only April 30 additions and their April 28/29 continuation interfaces."""
import hashlib,json,re,unittest
from pathlib import Path
from april30 import BASE,BASE_SCORE,NEW_SCENES,RANGES,APRIL29_FINGERPRINT

from chapter_test_fixture import fixture_reader
read = fixture_reader('april30')

class April30Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.old=json.loads(BASE_SCORE.read_text());cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json')
        cls.added=cls.score['steps'][len(cls.old['steps']):];cls.ids={s['node_id'] for s in cls.added if s['kind']=='message'}

    def test_complete_source_scope_and_reachable_translated_messages(self):
        from compile_chapters import tokens
        nodes={(n['source']['scene'],n['source']['text_id']):n for n in self.story['nodes']}
        expected=set()
        for scene in NEW_SCENES+list(RANGES):
            lo,hi=RANGES.get(scene,(1,100000))
            rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{scene}.json')['dialogue']}
            for _,text in tokens(scene,lo,hi):
                match=re.search(r'@mes\(\s*(\d+)',text)
                if not match:continue
                ident=int(match[1]);n=nodes[(scene,ident)];expected.add(n['id'])
                self.assertEqual(n['text'],rows[ident]['chinese'])
                self.assertEqual(self.score['review_routes'][n['id']]['day'],30)
        self.assertEqual(self.ids,expected);self.assertEqual(len(expected),4547)
        self.assertTrue(all(not n.get('placeholder') for n in self.story['nodes']))
        for s in self.added:
            if s['source']['file'] in ['seen5430.ss','seen7400.ss']:
                lo,hi=RANGES[s['source']['file'][:-3]]
                # Chapter annotations use line 1; all actual source operations stay bounded.
                if s['kind']!='chapter':self.assertTrue(lo<=s['source']['line']<=hi)
        self.assertEqual(sum(s['kind']=='choice' for s in self.added),8)
        self.assertEqual(sum(len(s['options']) for s in self.added if s['kind']=='choice'),17)

    def test_immutable_prefix_and_finished_save_continuations(self):
        for old,new in zip(self.old['steps'],self.score['steps']):
            expected=dict(old)
            if old['kind']=='goto' and old['target']==len(self.old['steps']):expected['target']=new['target']
            self.assertEqual(expected,new)
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==APRIL29_FINGERPRINT)
        self.assertEqual(revision['identity_through'],len(self.old['steps']))
        self.assertEqual(len(revision['finished_cursors']),10)
        self.assertEqual(set(revision['finished_cursors']),set(self.old['terminal_messages'])-set(self.score['terminal_messages']))
        older=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='8be357cb808e568e')
        for ident in ['chapter15.tomoyo.05042600','chapter15.yukine.08028490']:
            self.assertIn(ident,older['finished_cursors'])
        for ident in self.old['terminal_messages']:
            if ident.startswith('chapter16.') and '.nagisa.' not in ident and '.fuko.' not in ident and '.kotomi.' not in ident and '.ryou.' not in ident:
                self.assertIn(ident,self.score['terminal_messages']) # Baseball endings remain endings.

    def test_calendar_hidden_yukine_date_and_timeline_navigation(self):
        calendars=[s for s in self.added if s['kind']=='calendar_start']
        self.assertEqual(len(calendars),6)
        self.assertEqual({(s['id'],s['illustration'],s['date_resource'],s['label']) for s in calendars},{('0430','SCLAP02','SCLA0430_ZH','4月30日（周三）')})
        self.assertFalse(any(s['source']['file']=='seen5430.ss' for s in calendars))
        self.assertTrue(any(s['kind']=='assign' and s['variable']=='@日付表示' and s['value']=={'literal':0} and s['source']['file']=='seen5430.ss' for s in self.added))
        entries=[e for e in read('assets/story/checkpoints.json') if e['group']==18]
        self.assertEqual(entries[0]['calendar'],'0430');self.assertGreater(len(entries),71)
        self.assertTrue(all(e['node_id'] in self.ids for e in entries))
        scenes=[s for s in read('assets/story/timeline-scenes.json')['scenes'] if s['date']=='0430']
        self.assertEqual(len(scenes),72)
        for s in self.added:
            if s['kind']=='chapter':self.assertEqual(s['date'],'4月30日 · 第十七章')
        boundaries={s.get('next_scene') for s in self.added if s['kind']=='goto' and s['target']==len(self.score['steps'])}
        self.assertEqual(boundaries,{'seen1501','seen2501','seen3501','seen4501','seen6501','seen6445','seen5430:bounded-end','seen7400:bounded-end'})

    def test_new_art_provenance_and_actual_scene_bindings(self):
        rows=[r for r in read('assets/art/chapter-provenance.json') if '/april30/' in r['output']]
        self.assertEqual(len(rows),16);self.assertEqual(sum(r['alpha'] for r in rows),11)
        nodes={n['id']:n for n in self.story['nodes']};entries={e['resource']:e for e in read('assets/story/art-review-checkpoints.json')}
        for r in rows:
            raw=(BASE/r['output']).read_bytes();self.assertEqual(hashlib.sha256(raw).hexdigest(),r['sha256'])
            self.assertEqual(raw,Path(r['generated_source']).read_bytes());self.assertTrue(r['prompt'])
            for ref in r['reference_inputs']:self.assertEqual(hashlib.sha256((BASE/ref['path']).read_bytes()).hexdigest(),ref['sha256'])
            if r.get('runtime_variant_of'):
                self.assertEqual(r['gan'],'sshren10');self.assertIn(r['gan_pattern'],[1,2,3])
                n=nodes['chapter17.fuko.04059080'];self.assertIn(r['runtime_variant_of'],n['portraits'])
            else:
                n=nodes[entries[r['resource']]['node_id']];self.assertIn(n['id'],self.ids)
                self.assertTrue(r['resource'] in n['portraits'] or r['resource']==n['background'])

    def test_new_audio_retains_original_bytes(self):
        prior={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'}
        audio={r['output']:r for r in read('assets/audio/provenance.json')}
        for ident in {s['clip_id'] for s in self.added if s['kind']=='voice'}-prior:
            path=f'assets/audio/voice-{ident}.ogg';r=audio[path];raw=(BASE/path).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(),r['sha256']);self.assertEqual(raw,(BASE/r['decoded_source']).read_bytes())
        for s in self.added:
            if s['kind'] in ['sound','ambient']:self.assertTrue((BASE/f"assets/audio/effect-{s['resource']}.wav").is_file())

if __name__=='__main__':unittest.main()
