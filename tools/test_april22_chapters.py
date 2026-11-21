"""Source boundaries and navigation regressions for the April 22 extension."""
import json
import unittest
from pathlib import Path

BASE=Path(__file__).resolve().parents[1]

from chapter_test_fixture import fixture_reader
read = fixture_reader('april26')

class April22Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.score=read('assets/direction/opening-april26-complete-v5.json')
        cls.story=read('assets/story/opening-april26-complete-v5.json')

    def test_shared_content_and_later_days_have_explicit_boundaries(self):
        nodes={n['id']:n for n in self.story['nodes']}
        for ident in ['chapter8.yukine.08003260','chapter8.yukine.08003270']:
            self.assertEqual(self.score['review_routes'][ident]['day'],22)
        self.assertIn('fantasy.01002510',nodes)
        self.assertIn('kappei.11001500',nodes)
        self.assertIn('kappei.11006580',nodes)
        files={s['source']['file'] for s in self.score['steps']}
        self.assertIn('seen0423.ss',files)
        self.assertNotIn('seen0427.ss',files)
        self.assertTrue(any(s.get('next_scene')=='seen0428' and s['target']==len(self.score['steps']) for s in self.score['steps']))
        for s in self.score['steps']:
            if s['source']['file']=='seen6900.ss':self.assertLessEqual(s['source']['line'],735)
            if s['source']['file']=='seen7600.ss':self.assertLessEqual(s['source']['line'],2146)

    def test_tuesday_calendar_reuses_the_original_weekday_picture(self):
        calendar=next(s for s in self.score['steps'] if s['kind']=='calendar_start' and s['id']=='0422')
        self.assertEqual(calendar['illustration'],'SCLAP01')
        self.assertEqual(calendar['label'],'4月22日（周二）')
        self.assertTrue(calendar['creates_savepoint'])

    def test_fuko_skill_choice_and_master_banner_keep_source_text(self):
        skill=next(s for s in self.score['steps'] if s['kind']=='choice' and s['source']==dict(file='seen1002.ss',line=18))
        self.assertEqual([o['text_id'] for o in skill['options']],[17001020,17001030])
        self.assertEqual([o['level_variable'] for o in skill['options']],['@鼻からジュースを飲ませたＬＶ','@どこかに置いてきたＬＶ'])
        banner=next(s for s in self.score['steps'] if s['kind']=='skill_master')
        self.assertEqual(banner['text_id'],4000640)
        self.assertIn('風子',banner['japanese'])
        self.assertTrue(any(s['kind']=='sound' and s['resource']=='FUFAN00' for s in self.score['steps']))

    def test_every_new_resource_has_a_reachable_game_shot_and_recorded_input(self):
        records=[r for r in json.loads((BASE/'assets/art/chapter-provenance.json').read_text()) if '/april22/' in r['output']]
        self.assertEqual(len(records),44)
        resources=set()
        for node in self.story['nodes']:
            resources.add(node.get('background'));resources.update(node.get('portraits',[]))
        resources.update(s['resource'] for s in self.score['steps'] if s['kind'] in ['scene','prepare_scene'])
        for row in records:
            self.assertIn(row['resource'],resources)
            self.assertTrue((BASE/row['output']).is_file())
            self.assertTrue(row['reference_inputs'])
        entries=read('assets/story/checkpoints.json')
        self.assertEqual(sum(e['group']==10 for e in entries),153)
        art={e['resource'] for e in entries if e['group']==6}
        self.assertTrue({r['resource'] for r in records if r['alpha']}<=art)

if __name__=='__main__':unittest.main()
