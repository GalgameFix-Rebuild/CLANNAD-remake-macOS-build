"""Incremental checks for the complete April 28 source scope."""
import hashlib
import json
import unittest
from collections import Counter
from april28 import APRIL27_FINGERPRINT, BASE, BASE_SCORE, DATE_ID, NEW_SCENES, RANGES


from chapter_test_fixture import fixture_reader
read = fixture_reader('april28')


class April28Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.old=json.loads(BASE_SCORE.read_text())
        cls.score=read('assets/direction/opening.json')
        cls.story=read('assets/story/opening.json')
        cls.added=cls.score['steps'][len(cls.old['steps']):]
        cls.new_ids={s['node_id'] for s in cls.added if s['kind']=='message'}

    def test_existing_events_only_change_the_bounded_continuations(self):
        for old,new in zip(self.old['steps'],self.score['steps']):
            expected=dict(old)
            if old['kind']=='goto' and old['target']==len(self.old['steps']):
                expected['target']=new['target']
            self.assertEqual(expected,new)
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==APRIL27_FINGERPRINT)
        self.assertEqual(revision['identity_through'],len(self.old['steps']))
        self.assertEqual(len(revision['finished_cursors']),14)
        self.assertEqual(set(revision['finished_cursors']),set(self.old['terminal_messages'])-set(self.score['terminal_messages']))
        for pc in revision['finished_cursors'].values():self.assertLess(pc,len(self.score['steps']))

    def test_all_added_messages_have_executable_witnesses(self):
        self.assertGreater(len(self.new_ids),4500)
        nodes={n['id']:n for n in self.story['nodes']}
        self.assertTrue(self.new_ids<=nodes.keys())
        self.assertTrue(self.new_ids<=self.score['review_routes'].keys())
        seen=set();work=[self.story['start']]
        while work:
            id=work.pop()
            if id in seen:continue
            seen.add(id);n=nodes[id]
            work.extend(n.get('alternatives',[]));work.extend(o['target'] for o in n.get('choices',[]))
            if n.get('next'):work.append(n['next'])
        self.assertTrue(self.new_ids<=seen)
        self.assertFalse(any(n.get('placeholder') for n in nodes.values()))
        self.assertEqual({s['source']['file'][:-3] for s in self.added if s['kind']=='message'},set(NEW_SCENES)|set(RANGES)|{'seen0001'})
        for s in self.added:
            if s['source']['file'][:-3] in RANGES:
                lo,hi=RANGES[s['source']['file'][:-3]]
                self.assertTrue(lo<=s['source']['line']<=hi)
        self.assertEqual(self.score['coverage']['message_count'],len(nodes))

    def test_monday_calendar_and_navigation_have_real_source_entries(self):
        calendars=[s for s in self.added if s['kind']=='calendar_start']
        self.assertEqual(len(calendars),8)
        for s in calendars:
            self.assertEqual((s['id'],s['illustration'],s['date_resource']),('0428','SCLAP07','SCLA0428_ZH'))
        entries=[e for e in read('assets/story/checkpoints.json') if e['group']==16]
        self.assertGreater(len(entries),70)
        self.assertTrue(all(e['node_id'] in self.new_ids for e in entries))
        timeline=read('assets/story/timeline.json');new=[n for n in timeline['nodes'] if '0428' in n.get('dates',[n.get('date')])]
        self.assertGreater(len(new),70)
        self.assertTrue(any(n['kind']=='choice' for n in new))
        self.assertTrue(any('幻想世界 VII' in n.get('title','') for n in new))

    def test_new_art_and_audio_are_present_with_recorded_hashes(self):
        records=[r for r in read('assets/art/chapter-provenance.json') if '/april28/' in r['output']]
        self.assertEqual(len(records),13)
        self.assertEqual(sum(r['alpha'] for r in records),6)
        for r in records:
            self.assertEqual(hashlib.sha256((BASE/r['output']).read_bytes()).hexdigest(),r['sha256'])
            source=__import__('pathlib').Path(r['generated_source'])
            if source.is_file():self.assertEqual((BASE/r['output']).read_bytes(),source.read_bytes())
            self.assertTrue(r['prompt']);self.assertTrue(r['reference_inputs'])
        audio={r['output']:r for r in read('assets/audio/provenance.json')}
        prior_voices={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'}
        for ident in {s['clip_id'] for s in self.added if s['kind']=='voice'}-prior_voices:
            path=f'assets/audio/voice-{ident}.ogg';r=audio[path];raw=(BASE/path).read_bytes()
            self.assertEqual(hashlib.sha256(raw).hexdigest(),r['sha256'])
            source=BASE/r['decoded_source']
            if source.is_file():self.assertEqual(raw,source.read_bytes())
        for s in self.added:
            if s['kind']=='voice':self.assertTrue((BASE/f"assets/audio/voice-{s['clip_id']}.ogg").is_file(),s)
            if s['kind'] in ['sound','ambient']:self.assertTrue((BASE/f"assets/audio/effect-{s['resource']}.wav").is_file(),s)

    def test_nested_menu_entries_connect_before_any_new_dialogue(self):
        from export_timeline import build_timeline,choice_id
        messages=[dict(id=id,text=id,source=dict(scene='fixture',line=i+1)) for i,id in enumerate(['start','a','b','c','d'])]
        story=dict(id='fixture',start='start',nodes=messages)
        steps=[dict(kind='choice',source=dict(file='fixture.ss',line=10+i),options=[dict(text=str(v),text_id=v) for v in pair]) for i,pair in enumerate([(11,12),(21,22),(31,32)])]
        ids=[choice_id(s) for s in steps]
        score=dict(steps=steps,review_routes={m['id']:dict(day=28) for m in messages},
            menu_entries=[dict(owner='start',menu_id=ids[0])],
            menu_links=[dict(owner='start',option_id=11,next_menu_id=ids[1]),dict(owner='start',option_id=12,next_menu_id=ids[2])])
        meta=dict(scenes=[dict(id='scene.start',script='fixture',entry_message='start',date='0428',title='Nested menus',route_tags=['common'])])
        links=[('start',id,option) for id,option in [('a',21),('b',22),('c',31),('d',32)]]
        timeline=build_timeline(story,score,meta,links)
        self.assertIn(dict(source='scene.start',target=ids[0]),timeline['links'])
        self.assertEqual(sum(n['kind']=='choice' for n in timeline['nodes']),3)

    def test_violin_and_botan_source_commands_are_retained(self):
        modes=[s for s in self.added if s['kind']=='continuous_shake']
        self.assertTrue(any(s.get('vertical_amplitude',0) for s in modes))
        self.assertTrue(any(s.get('stop_duration_ms')==500 for s in modes))
        self.assertTrue(any(s['kind']=='portrait_motion' and s['motion']=='spin' for s in self.added))
        self.assertTrue(any(s['kind']=='fantasy_title' and s['number']==7 for s in self.added))


if __name__=='__main__':unittest.main()
