"""Original-day completeness, calendar, continuation and art for April 27."""
import hashlib
import json
import re
import unittest
from pathlib import Path
BASE=Path(__file__).resolve().parents[1]
from chapter_test_fixture import fixture_reader
read = fixture_reader('april27')

class April27Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.story=read('assets/story/opening-april27-complete-v5.json');cls.score=read('assets/direction/opening-april27-complete-v5.json')

    def test_every_original_day27_message_is_present_on_its_actual_date(self):
        from compile_chapters import SCENES,tokens
        nodes={(p['source']['scene'],p['source']['text_id']):n
               for n in self.story['nodes'] for p in n.get('parallel',[n])}
        count=0
        for scene,first,last in [('seen1427',1,99999),('seen4427',1,99999),('seen6427',1,99999),('seen6727',1,99999),('seen7400',5488,8116)]:
            self.assertIn(scene,SCENES)
            for _,text in tokens(scene,first,last):
                m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
                if not m:continue
                node=nodes[(scene,int(m[1]))];count+=1
                self.assertEqual(self.score['review_routes'][node['id']]['day'],27,node['id'])
        # Two parallel conversations combine two source messages into one node.
        self.assertEqual(count,2127)
        old={s['node_id'] for s in read('assets/direction/opening-april26-complete-v5.json')['steps'] if s['kind']=='message'}
        self.assertEqual(len({n['id'] for n in self.story['nodes']}-old),2125)
        self.assertTrue(old<={n['id'] for n in self.story['nodes']})

    def test_shared_mei_stops_before28_and_other_future_sections_stay_outside(self):
        steps=self.score['steps']
        for script,last in [('seen7400',8116),('seen7600',2146),('seen7500',4385),('seen6900',735),('seen6444',528)]:
            self.assertEqual(max(s['source']['line'] for s in steps if s['source']['file']==script+'.ss'),last)
        self.assertFalse(any(re.fullmatch(r'seen[0-6]428\.ss|seen6728\.ss',s['source']['file']) for s in steps))
        ids={n['id'] for n in self.story['nodes']}
        self.assertIn('mei.07027050',ids);self.assertNotIn('mei.07027060',ids)
        self.assertNotIn('fantasy.01004420',ids)

    def test_sunday_calendar_has_five_real_route_entries_and_navigation(self):
        starts=[s for s in self.score['steps'] if s['kind']=='calendar_start' and s['id']=='0427']
        self.assertEqual(len(starts),5)
        self.assertEqual({(s['illustration'],s['label']) for s in starts},{('SCLAP06','4月27日（周日）')})
        entries=[e for e in read('assets/story/checkpoints.json') if e['group']==15]
        self.assertTrue(entries);self.assertEqual(entries[0]['calendar'],'0427')
        for entry in entries:
            self.assertEqual(self.score['review_routes'][entry['node_id']]['day'],27)

    def test_former_release_boundaries_resume_their_own_route(self):
        old=read('assets/direction/opening-april26-complete-v5.json')
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='b19aa43b024cb295')
        expected=set(old['terminal_messages'])-set(self.score['terminal_messages'])
        self.assertTrue(expected)
        self.assertEqual(expected,set(revision['finished_cursors'])-{'misae.10006200'})
        for ident in expected:self.assertLess(revision['finished_cursors'][ident],len(self.score['steps']))
        for ident in set(old['terminal_messages'])-expected:self.assertIn(ident,self.score['terminal_messages'])

    def test_each_new_image_is_unchanged_from_generation_and_bound_in_day27(self):
        rows=[r for r in read('assets/art/chapter-provenance.json') if '/april27/' in r['output']]
        self.assertEqual(len(rows),19);self.assertEqual(sum(r['alpha'] for r in rows),17)
        nodes={n['id']:n for n in self.story['nodes']};entries={e['resource']:e for e in read('assets/story/art-review-checkpoints.json')}
        for row in rows:
            self.assertEqual(row['generator'],'built-in image_gen')
            self.assertEqual(hashlib.sha256((BASE/row['output']).read_bytes()).hexdigest(),row['sha256'])
            self.assertEqual(hashlib.sha256(Path(row['generated_source']).read_bytes()).hexdigest(),row['sha256'])
            self.assertTrue(row['prompt']);self.assertTrue(row['reference_inputs'])
            for ref in row['reference_inputs']:
                self.assertEqual(hashlib.sha256((BASE/ref['path']).read_bytes()).hexdigest(),ref['sha256'])
            node=nodes[entries[row['resource']]['node_id']]
            self.assertIn(row['resource'],[node['background'],*node['portraits']])
            self.assertEqual(self.score['review_routes'][node['id']]['day'],27)

    def test_new_japanese_dialogue_and_choice_labels_match_the_official_table(self):
        import csv
        japanese=read('assets/story/japanese.json');rows={}
        for path in sorted((BASE/'reference/original/localization').glob('text*.csv')):
            with path.open(encoding='utf-8-sig') as f:
                for row in csv.reader(f):
                    if len(row)>=5 and row[-1].isdigit():rows[int(row[-1])]=row
        for node in self.story['nodes']:
            if self.score['review_routes'][node['id']]['day']!=27:continue
            parts=node.get('parallel',[node]);texts=[];speakers=[]
            for part in parts:
                row=rows[part['source']['text_id']];texts.append(row[2]);speakers.append(row[1].strip('【】'))
            self.assertEqual(japanese['messages'][node['id']],dict(text='　　'.join(texts),speaker=' / '.join(speakers)))
        for step in self.score['steps']:
            if step['kind']!='choice' or step['source']['file'] not in ['seen1427.ss','seen6427.ss','seen6727.ss']:continue
            for option in step['options']:
                self.assertEqual(japanese['choices'][str(option['text_id'])],rows[option['text_id']][2])

    def test_all_six_new_choices_and_their_options_have_real_navigation_links(self):
        from export_timeline import choice_id
        timeline=read('assets/story/timeline.json');nodes={n['id']:n for n in timeline['nodes']}
        choices=[s for s in self.score['steps'] if s['kind']=='choice' and s['source']['file'] in ['seen1427.ss','seen6427.ss','seen6727.ss']]
        self.assertEqual(len(choices),6)
        for step in choices:
            menu=nodes[choice_id(step)];self.assertEqual(menu['date'],'0427')
            self.assertEqual([o['text'] for o in menu['options']],[o['text'] for o in step['options']])
            for option in menu['options']:
                self.assertTrue(any(e['source']==menu['id'] and e.get('option_id')==option['id'] for e in timeline['links']))

if __name__=='__main__':unittest.main()
