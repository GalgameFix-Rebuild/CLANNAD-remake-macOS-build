"""Validate only April 29 additions and their date-28 continuation interface."""
import hashlib,json,re,unittest
from pathlib import Path
from april29 import BASE,BASE_SCORE,NEW_SCENES,RANGES,APRIL28_FINGERPRINT

from chapter_test_fixture import fixture_reader
read = fixture_reader('april29')

class April29Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.old=json.loads(BASE_SCORE.read_text());cls.score=read('assets/direction/opening-april29-complete-v5.json');cls.story=read('assets/story/opening-april29-complete-v5.json')
        cls.added=cls.score['steps'][len(cls.old['steps']):];cls.ids={s['node_id'] for s in cls.added if s['kind']=='message'}

    def test_source_messages_and_original_translation_are_complete(self):
        from compile_chapters import tokens
        nodes={(p['source']['scene'],p['source']['text_id']):n for n in self.story['nodes'] for p in n.get('parallel',[n])}
        source_ids=set()
        for scene in NEW_SCENES+list(RANGES):
            lo,hi=RANGES.get(scene,(1,100000))
            for _,text in tokens(scene,lo,hi):
                m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
                if m:
                    n=nodes[(scene,int(m[1]))];source_ids.add(n['id'])
                    self.assertEqual(self.score['review_routes'][n['id']]['day'],29)
        self.assertEqual(self.ids,source_ids);self.assertEqual(len(self.ids),4439)
        self.assertTrue(self.ids<=self.score['review_routes'].keys())
        for s in self.added:
            if s['source']['file']=='seen7400.ss':self.assertLessEqual(s['source']['line'],11690)
        self.assertFalse(any(n.get('placeholder') for n in self.story['nodes']))

    def test_prefix_is_immutable_except_declared_boundary_targets(self):
        for old,new in zip(self.old['steps'],self.score['steps']):
            expected=dict(old)
            if old['kind']=='goto' and old['target']==len(self.old['steps']):expected['target']=new['target']
            self.assertEqual(expected,new)
        r=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==APRIL28_FINGERPRINT)
        self.assertEqual(r['identity_through'],len(self.old['steps']))
        self.assertEqual(len(r['finished_cursors']),12)
        self.assertEqual(set(r['finished_cursors']),set(self.old['terminal_messages'])-set(self.score['terminal_messages']))
        # These two routes skip the holiday in the original script.
        self.assertIn('chapter15.tomoyo.05042600',self.score['terminal_messages'])
        self.assertIn('chapter15.yukine.08028490',self.score['terminal_messages'])
        for pc in r['finished_cursors'].values():self.assertLess(pc,len(self.score['steps']))

    def test_holiday_calendar_navigation_and_timeline(self):
        starts=[s for s in self.added if s['kind']=='calendar_start']
        self.assertEqual(len(starts),7)
        self.assertEqual({(s['id'],s['illustration'],s['date_resource'],s['label']) for s in starts},{('0429','SCLAP01','SCLA0429_ZH','4月29日（周二）')})
        entries=[e for e in read('assets/story/checkpoints.json') if e['group']==17]
        self.assertEqual(entries[0]['calendar'],'0429');self.assertGreater(len(entries),72)
        self.assertTrue(all(e['node_id'] in self.ids for e in entries))
        timeline=read('assets/story/timeline.json')
        self.assertGreater(sum('0429' in n.get('dates',[n.get('date')]) for n in timeline['nodes']),72)
        for s in self.added:
            if s['kind']=='chapter':self.assertEqual(s['date'],'4月29日 · 第十六章')

    def test_new_art_audio_and_real_game_checkpoints(self):
        rows=[r for r in read('assets/art/chapter-provenance.json') if '/april29/' in r['output']]
        self.assertEqual(len(rows),99);self.assertEqual(sum(r['alpha'] for r in rows),93)
        nodes={n['id']:n for n in self.story['nodes']};entries={e['resource']:e for e in read('assets/story/art-review-checkpoints.json')}
        for r in rows:
            raw=(BASE/r['output']).read_bytes();self.assertEqual(hashlib.sha256(raw).hexdigest(),r['sha256'])
            self.assertEqual(raw,Path(r['generated_source']).read_bytes());self.assertTrue(r['prompt']);self.assertTrue(r['reference_inputs'])
            for ref in r['reference_inputs']:self.assertEqual(hashlib.sha256((BASE/ref['path']).read_bytes()).hexdigest(),ref['sha256'])
            n=nodes[entries[r['resource']]['node_id']];self.assertIn(n['id'],self.ids)
            self.assertTrue(r['resource'] in n['portraits'] or r['resource']==n['background'])
        oldvoices={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'}
        audio={r['output']:r for r in read('assets/audio/provenance.json')}
        for ident in {s['clip_id'] for s in self.added if s['kind']=='voice'}-oldvoices:
            path=f'assets/audio/voice-{ident}.ogg';r=audio[path];raw=(BASE/path).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(),r['sha256']);self.assertEqual(raw,(BASE/r['decoded_source']).read_bytes())
        for s in self.added:
            if s['kind'] in ['sound','ambient']:self.assertTrue((BASE/f"assets/audio/effect-{s['resource']}.wav").is_file())

    def test_partial_skill_witnesses_do_not_loop_before_a_valid_boundary(self):
        import tempfile
        from unittest.mock import patch
        import april28_seeds
        old=dict(steps=[
            dict(kind='choice',variable='@choice',options=[dict(text='retry'),dict(text='leave')]),
            dict(kind='branch',left=dict(variable='@choice'),op='==',right=dict(literal=0),false_target=3),
            dict(kind='goto',target=0),dict(kind='goto',target=4)],
            review_routes=dict(partial=dict(initial_flags={},choices=[]),complete=dict(initial_flags={},choices=[1])))
        steps=[*old['steps'],dict(kind='message',node_id='next')]
        with tempfile.TemporaryDirectory() as folder, patch.object(april28_seeds,'BASE',Path(folder)):
            data=april28_seeds.boundary_seeds(old,steps,batch='test')
        self.assertEqual(len(data['seeds']),1)
        self.assertEqual(data['seeds'][0]['pc'],4)
        self.assertEqual(data['seeds'][0]['selected'],[1])

    def test_completed_route_light_and_baseball_endings(self):
        routes=self.score['review_routes']
        self.assertEqual(routes['chapter16.nagisa.18083860']['initial_flags']['@風子シナリオをクリアした'],1)
        self.assertGreater(routes['chapter16.nagisa.18083860']['initial_flags']['@光'],0)
        self.assertTrue(any(s['kind']=='light_release' and s['show'] for s in self.added))
        self.assertTrue(any(s['kind']=='baseball_credits' and s['show'] for s in self.added))
        self.assertTrue(any(s['kind']=='music' and s['resource']=='BGM33' and s['looping'] is False for s in self.added))
        self.assertIn('chapter16.90400',self.score['terminal_messages'])
        self.assertGreaterEqual(sum(s['kind']=='choice' and len(s['options'])==5 for s in self.added),1)

if __name__=='__main__':unittest.main()
