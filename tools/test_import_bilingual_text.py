import csv
import json
import unittest
from import_bilingual_text import BASE, OUTPUT, build_catalogue


@unittest.skipUnless((BASE / 'reference/original/localization').is_dir(), 'Original text reference is local developer data')
class BilingualTextTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.story = json.loads((BASE / 'assets/story/opening.json').read_text())
        cls.score = json.loads((BASE / 'assets/direction/opening.json').read_text())
        cls.catalogue = build_catalogue(cls.story, cls.score)

    def test_every_message_and_choice_has_a_japanese_entry(self):
        self.assertEqual(set(self.catalogue['messages']), {n['id'] for n in self.story['nodes']})
        self.assertTrue(all(m['text'] for m in self.catalogue['messages'].values()))
        ids = {str(o['text_id']) for s in self.score['steps'] if s['kind'] == 'choice' for o in s['options']}
        self.assertEqual(set(self.catalogue['choices']), ids)
        self.assertEqual(self.catalogue['messages']['hill.question']['text'], '「この学校は、好きですか」')
        self.assertEqual(self.catalogue['messages']['hill.question']['speaker'], '女の子')

    def test_catalogue_is_reproducible_and_parallel_lines_retain_all_speakers(self):
        self.assertEqual(json.loads(OUTPUT.read_text()), self.catalogue)
        for node in self.story['nodes']:
            if node.get('parallel'):
                entry = self.catalogue['messages'][node['id']]
                self.assertEqual(entry['text'].count('　　'), len(node['parallel']) - 1)
                self.assertEqual(entry['speaker'].count(' / '), len(node['parallel']) - 1)

    def test_after_story_chinese_speakers_use_official_name_table(self):
        names = {}
        with (BASE / 'reference/original/localization/text23.dbs.csv').open(encoding='utf-8-sig') as f:
            for row in csv.reader(f):
                if row[0].isdigit():
                    names.setdefault(row[1], row[2])
        entry = self.score['entry_points']['after-story']['cursor']
        for node in self.story['nodes']:
            if self.score['review_routes'].get(node['id'], {}).get('start_cursor') != entry:
                continue
            japanese = self.catalogue['messages'][node['id']]['speaker'].split(' / ')
            parts = node.get('parallel', [node])
            self.assertEqual(len(parts), len(japanese), node['id'])
            for part, original in zip(parts, japanese):
                if original in names and (original, part['speaker']) != ('声', '声音'):
                    self.assertEqual(part['speaker'], names[original], node['id'])
            self.assertEqual(node['speaker'], ' / '.join(p['speaker'] for p in parts), node['id'])


if __name__ == '__main__':
    unittest.main()
