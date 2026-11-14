"""Regression checks for source boundaries, comment handling and temporal order."""
import unittest
from unittest.mock import patch

from parse_opening_direction import Compiler, psc_definition, transitions, uncomment


class OpeningDirectionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = Compiler().result()
        cls.steps = cls.data['steps']

    def test_comment_lexer_preserves_lines_and_quoted_text(self):
        text = '; @KOE(1)\n // @KOE(2)\n/* @mes(3)\nmore */\nfile("https://example.test/a") // note\n@mes(4)'
        cleaned = uncomment(text)
        self.assertEqual(cleaned.count('\n'), text.count('\n'))
        self.assertNotIn('@KOE', cleaned)
        self.assertNotIn('@mes(3)', cleaned)
        self.assertIn('"https://example.test/a"', cleaned)
        self.assertIn('@mes(4)', cleaned)

    def test_farcall_returns_before_later_labels_and_exactly_covers_excerpt(self):
        messages = [step for step in self.steps if step['kind'] == 'message']
        self.assertEqual(len(messages), 89)
        self.assertEqual([step['text_id'] for step in messages[:22]], list(range(1000020, 1000240, 10)))
        self.assertEqual([step['text_id'] for step in messages[22:]], list(range(20, 690, 10)))
        last_child = next(i for i, step in enumerate(self.steps) if step['kind'] == 'return')
        first_hill = next(i for i, step in enumerate(self.steps) if step.get('node_id') == 'hill.00020')
        self.assertLess(last_child, first_hill)
        self.assertNotIn('BG301', [step.get('resource') for step in self.steps])
        self.assertEqual(self.steps[-1]['node_id'], 'hill.uphill')

    def test_next_two_shots_keep_original_order_transitions_and_silent_lines(self):
        tail = self.steps[next(i for i, step in enumerate(self.steps)
                              if step.get('resource') == 'FGNG01E'):]
        self.assertEqual([step['resource'] for step in tail if step['kind'] == 'scene'], ['FGNG01E', 'BG011'])
        self.assertEqual([step['text_id'] for step in tail if step['kind'] == 'message'], [650, 660, 670, 680])
        changes = [step for step in tail if step['kind'] == 'scene']
        self.assertEqual([(s['macro'], s['effect_id'], s['duration_ms']) for s in changes], [('FG00', 0, 500), ('BC00', 4, 2000)])
        self.assertFalse(any(step['kind'] in ['voice', 'music', 'music_fade'] for step in tail))

    def test_sky_is_produced_by_psc_layers_not_disabled_background_command(self):
        resources = [step['resource'] for step in self.steps if step['kind'] == 'scene']
        self.assertEqual(resources[:2], ['SIRO', 'BG300'])
        self.assertNotIn('BG080', resources)
        psc6 = next(i for i, step in enumerate(self.steps) if step['kind'] == 'psc_start' and step['index'] == 6)
        before = self.steps[psc6-2:psc6]
        self.assertEqual(before[0]['kind'], 'window')
        self.assertEqual(before[0]['show'], False)
        self.assertEqual(before[1]['duration_ms'], 900)
        self.assertEqual(self.steps[psc6+1]['duration_ms'], 6250)
        self.assertTrue(self.steps[psc6+1]['interruptible'])

    def test_fade_and_wait_are_parallel_not_combined_into_double_duration(self):
        fade = next(i for i, step in enumerate(self.steps)
                    if step['kind'] == 'music_fade' and step['duration_ms'] == 2500)
        self.assertEqual(self.steps[fade+1]['kind'], 'wait')
        self.assertEqual(self.steps[fade+1]['duration_ms'], 2500)
        self.assertEqual(self.steps[fade+2]['kind'], 'music')
        self.assertEqual(self.steps[fade+2]['resource'], 'BGM02A')
        self.assertFalse(self.steps[fade]['wait'])

    def test_actual_wipe_values_override_outdated_inline_comments(self):
        table = transitions()
        self.assertEqual(table['0']['duration_ms'], 500)
        self.assertEqual(table['4']['duration_ms'], 2000)
        self.assertEqual(table['0']['engine_wipe_id'], 0)
        self.assertEqual(table['4']['engine_wipe_id'], 0)

    def test_psc_numeric_branches_keep_distinct_parallel_object_groups(self):
        for index in range(7):
            value = psc_definition(index)
            self.assertEqual(len(value['layers']), 4)
            self.assertTrue(all(layer['visible'] for layer in value['layers']))
        self.assertEqual(psc_definition(0)['reset_objects'], [0, 1, 2, 3])
        self.assertEqual(psc_definition(1)['reset_objects'], [10, 11, 12, 13])
        sky = psc_definition(6)['layers']
        self.assertEqual([layer['resource'] for layer in sky], ['SPSCKEY00', 'SPSCKEY10', 'SPSCKEY20', 'SPSCKEY30'])
        self.assertEqual([layer['position'] for layer in sky], [[0, -480], [395, 376], [0, -139], [443, 398]])
        self.assertEqual([layer.get('blend_id') for layer in sky], [None, None, 1, 1])

    def test_unknowns_remain_visible_and_no_visual_commands_disappear(self):
        self.assertEqual(self.data['coverage']['unresolved_visual'], [])
        metadata = [step for step in self.steps if step['kind'] == 'unsupported']
        self.assertTrue(metadata)
        self.assertEqual({step['classification'] for step in metadata}, {'nonvisual_metadata'})
        self.assertTrue(all(step['source']['line'] > 0 for step in self.steps))

    def test_unknown_command_with_metadata_like_prefix_is_not_silently_ignored(self):
        compiler = Compiler()
        with patch('parse_opening_direction.cleaned_lines', return_value=[(1, '#Z00'), (2, '@日付アニメ不明()')]):
            compiler.compile_scene('seen0414')
        self.assertEqual(compiler.steps[-1]['kind'], 'unsupported')
        self.assertEqual(compiler.steps[-1]['classification'], 'unresolved_visual')


if __name__ == '__main__':
    unittest.main()
