"""Source, route-date, release-save and art coverage for the thirteenth chapter."""
import hashlib
import json
import re
import unittest
from pathlib import Path

BASE=Path(__file__).resolve().parents[1]
from chapter_test_fixture import fixture_reader
read = fixture_reader('april26')

class April26Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.story=read('assets/story/opening.json');cls.score=read('assets/direction/opening.json')

    def test_all_active_original_messages_in_the_new_scripts_are_included_on_day26(self):
        from compile_chapters import SCENES,SOURCE_RANGES,tokens
        excluded={(r['source']['scene'],r['source']['text_id']) for r in self.score['coverage']['excluded_source_messages']}
        nodes={(part['source']['scene'],part['source']['text_id']):n
               for n in self.story['nodes'] for part in n.get('parallel',[n])}
        scenes=[f'seen{i}426' for i in range(7)]+['seen6726','seen6444','seen1006']
        for scene in scenes:
            self.assertIn(scene,SCENES)
            for first,last in SOURCE_RANGES.get(scene,[(1,99999)]):
                for _,text in tokens(scene,first,last):
                    m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
                    if not m or (scene,int(m[1])) in excluded:continue
                    node=nodes[(scene,int(m[1]))]
                    self.assertEqual(self.score['review_routes'][node['id']]['day'],26,node['id'])

    def test_shared_dates_are_complete_and_do_not_enter_later_sections(self):
        steps=self.score['steps'];nodes={n['id']:n for n in self.story['nodes']}
        for scene,last in [('seen6900',735),('seen7400',8116),('seen7600',2146),('seen6444',528),('seen7500',4385)]:
            local=[s for s in steps if s['source']['file']==scene+'.ss']
            self.assertLessEqual(max(s['source']['line'] for s in local),last)
        for ident in ['mei.07012810','mei.07018660','kappei.11006600','kappei.11007750','nagisa-mei.18154770']:
            self.assertEqual(self.score['review_routes'][ident]['day'],26)
        for ident in ['mei.07027060','kappei.11007770','misae.10014770']:
            self.assertNotIn(ident,nodes)
        self.assertFalse(any(re.fullmatch(r'seen[0-6]428\.ss',s['source']['file']) for s in steps))
        self.assertTrue(any(s.get('next_scene')=='seen0428' and s['target']==len(steps) for s in steps))

    def test_nagisa_fantasy_interlude_belongs_to26_before_its_calendar(self):
        for number in range(1003740,1004400,10):
            ident=f'fantasy.{number:08d}'
            routes=[self.score['review_routes'][ident]]
            routes.extend(r for key,r in self.score['dated_review_routes'].items() if key.split(':',1)[1]==ident)
            self.assertEqual({r['day'] for r in routes},{26},ident)
        steps=self.score['steps'];entry=next(i for i,s in enumerate(steps) if s['source']==dict(file='seen6426.ss',line=6))
        self.assertEqual(steps[entry]['kind'],'chapter')
        self.assertEqual(steps[entry]['date'],'4月26日 · 第十三章')
        self.assertEqual(steps[entry+1]['kind'],'call')
        self.assertEqual(steps[entry+1]['entry'],6)
        calendars=[s for s in steps if s['kind']=='calendar_start' and s['id']=='0426']
        self.assertEqual(len(calendars),8)
        self.assertEqual({(s['illustration'],s['label']) for s in calendars},{('SCLAP05','4月26日（周六）')})

    def test_each_formerly_bounded_release_ending_has_its_own_continuation(self):
        old=read('assets/direction/opening-april25-complete-v5.json')
        retained=set(self.score['terminal_messages'])
        continuing=set(old['terminal_messages'])-retained
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='77fe77fd48f97c00')
        self.assertTrue(continuing)
        self.assertEqual(continuing,set(revision['finished_cursors'])-{'misae.10006200'})
        for ident in continuing:self.assertLess(revision['finished_cursors'][ident],len(self.score['steps']))
        for ident in ['misae.10014620','misae.10014760','sunohara-ending.06001960','school-ending.00091040']:
            self.assertIn(ident,retained)
        current={n['id'] for n in self.story['nodes']}
        self.assertTrue({s['node_id'] for s in old['steps'] if s['kind']=='message'}<=current)

    def test_prank6_retains_the_plain_cancel_option_beside_four_level_labels(self):
        menu=next(s for s in self.score['steps'] if s['kind']=='choice' and s['source']['file']=='seen1006.ss')
        self.assertEqual([o['text_id'] for o in menu['options']],[17001020,17001030,17001040,17001050,4013310])
        self.assertTrue(all('level_variable' in o for o in menu['options'][:4]))
        self.assertNotIn('level_variable',menu['options'][4])
        self.assertEqual(menu['options'][4]['text'],'算了')

    def test_kotomi_speakers_are_localized_without_changing_japanese_names(self):
        from compile_chapters import Compiler,tokens
        japanese=read('assets/story/japanese.json')['messages']
        nodes={n['id']:n for n in self.story['nodes']}
        screenshot=nodes['chapter13.kotomi.03043730']
        self.assertEqual(screenshot['text'],'「不，不是的。」')
        self.assertEqual(screenshot['speaker'],'琴美')
        self.assertEqual(japanese[screenshot['id']]['speaker'],'ことみ')
        kotomi=[n for n in self.story['nodes'] if japanese[n['id']]['speaker']=='ことみ']
        self.assertTrue(kotomi)
        for node in kotomi:self.assertEqual(node['speaker'],'琴美',node['id'])
        # Compile the actual source line too, so regenerating the catalogue
        # cannot silently restore the Japanese label in the Chinese export.
        scene=screenshot['source']['scene'];line=screenshot['source']['line']
        source=next(text for number,text in tokens(scene,line,line) if '@mes(' in text)
        compiler=Compiler();compiler.statement(scene,line,source)
        self.assertEqual(compiler.nodes[-1]['speaker'],'琴美')

    def test_every_added_image_has_recorded_original_input_and_a_real_day26_shot(self):
        rows=[r for r in read('assets/art/chapter-provenance.json') if '/april26/' in r['output']]
        self.assertEqual(len(rows),56)
        self.assertEqual(sum(r['alpha'] for r in rows),48)
        entries={e['resource']:e for e in read('assets/story/art-review-checkpoints.json')}
        nodes={n['id']:n for n in self.story['nodes']}
        for row in rows:
            self.assertEqual(row['alpha'],row['resource'].startswith('CG'));self.assertEqual(row['generator'],'built-in image_gen')
            self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
            self.assertTrue(row['prompt']);self.assertTrue(row['reference_inputs'])
            for ref in row['reference_inputs']:
                self.assertEqual(hashlib.sha256((BASE/ref['path']).read_bytes()).hexdigest(),ref['sha256'])
            node=nodes[entries[row['resource']]['node_id']]
            self.assertIn(row['resource'],[node['background'],*node['portraits']])
            self.assertEqual(self.score['review_routes'][node['id']]['day'],26)

if __name__=='__main__':unittest.main()
