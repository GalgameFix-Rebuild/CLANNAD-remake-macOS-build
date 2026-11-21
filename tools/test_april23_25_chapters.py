"""Scope, persistent-profile and asset regressions for April 23–25."""
import hashlib
import json
from pathlib import Path
import unittest

BASE=Path(__file__).resolve().parents[1]

from chapter_test_fixture import fixture_reader
read = fixture_reader('april25')

class April23To25Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.story=read('assets/story/opening.json')
        cls.score=read('assets/direction/opening.json')

    def test_previous_dialogue_ids_are_preserved(self):
        old=read('assets/direction/opening-april22-complete-v5.json')
        current={n['id']:n for n in self.story['nodes']}
        previous={s['node_id'] for s in old['steps'] if s['kind']=='message'}
        self.assertEqual(len(previous),17759)
        self.assertTrue(previous<=current.keys())

    def test_weekday_calendars_and_bounded_route_ends(self):
        steps=self.score['steps']
        for day,picture in [(23,'SCLAP02'),(24,'SCLAP03'),(25,'SCLAP04')]:
            calendars=[s for s in steps if s['kind']=='calendar_start' and s['id']==f'04{day}']
            self.assertTrue(calendars)
            self.assertEqual({s['illustration'] for s in calendars},{picture})
        self.assertFalse(any(s['source']['file'].removesuffix('.ss') in {f'seen{i}428' for i in range(7)} for s in steps))
        for scene,last in [('seen7400',3934),('seen7600',1787)]:
            local=[s for s in steps if s['source']['file']==scene+'.ss']
            self.assertEqual(max(s['source']['line'] for s in local),last)
            self.assertTrue(any(s.get('next_scene')==scene+':bounded-end' and s['target']==len(steps) for s in local))

    def test_fuko_master_cameos_have_real_persistent_profile_paths(self):
        routes=self.score['review_routes']
        ids=[f'chapter10.tomoyo.{i:08d}' for i in range(5029700,5030001,10)]
        ids += [f'chapter11.tomoyo.{i:08d}' for i in range(5035860,5035921,10)]
        self.assertEqual(len(ids),38)
        for ident in ids:
            self.assertEqual(routes[ident]['initial_flags']['@風子マスター'],1)
            self.assertEqual(routes[ident]['initial_flags']['@トゥルーエンドを見た'],1)
        self.assertEqual(self.score['coverage']['initial_flag_fixtures'],14)

    def test_all_art_assets_have_current_hashes_and_native_shot_entries(self):
        records=[r for r in read('assets/art/chapter-provenance.json') if '/april23-25/' in r['output']]
        self.assertEqual(len(records),84)
        self.assertEqual(sum(r['alpha'] for r in records),63)
        self.assertEqual(sum(r['resource'].startswith('FG') for r in records),12)
        entries={e['resource']:e for e in read('assets/story/art-review-checkpoints.json')}
        nodes={n['id']:n for n in self.story['nodes']}
        for row in records:
            self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
            self.assertTrue(row['reference_inputs'])
            self.assertTrue(row['prompt'])
            node=nodes[entries[row['resource']]['node_id']]
            self.assertIn(row['resource'],[node['background'],*node['portraits']])

    def test_menu_only_changes_are_preserved_in_timeline(self):
        from export_timeline import choice_id,option_id
        menus={(s['source']['file'],s['source']['line']):s for s in self.score['steps'] if s['kind']=='choice'}
        timeline=read('assets/story/timeline.json')
        links={(s['source'],s['target'],s.get('option_id')) for s in timeline['links']}
        rows=[r for r in self.score['menu_links'] if r['owner']=='chapter11.yukine.08012940' and r['option_id']==8012970]
        self.assertTrue(rows)
        source=next(s for s in menus.values() if any(o['text_id']==8012970 for o in s['options']))
        for row in rows:
            target=menus[(row['next_source']['file'],row['next_source']['line'])]
            self.assertIn((choice_id(source),choice_id(target),option_id('seen5424',8012970)),links)

if __name__=='__main__':unittest.main()
