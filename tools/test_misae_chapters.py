"""Regressions for the dated April 22–25 continuation in seen7500."""
import json
import unittest
from pathlib import Path

BASE=Path(__file__).resolve().parents[1]

from chapter_test_fixture import fixture_reader
read = fixture_reader('april25')

class MisaeContinuationTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.story=read('assets/story/opening.json')
        cls.score=read('assets/direction/opening.json')

    def test_every_active_source_message_and_voice_is_included_on_its_authored_date(self):
        from compile_chapters import tokens
        import re
        nodes={n['source']['text_id']:n for n in self.story['nodes'] if n['source']['scene']=='seen7500'}
        for day,first,last,count,voices in [(22,1662,2131,151,112),(23,2132,3620,437,295),
                                          (24,3621,4105,158,114),(25,4106,4385,98,46)]:
            active=tokens('seen7500',first,last)
            ids={int(m[1]) for _,text in active if (m:=re.search(r'@mes\(\s*(\d+)',text))}
            clips={m[1] for _,text in active if (m:=re.search(r'@KOE\((\d+)',text))}
            self.assertEqual(len(ids),count)
            self.assertEqual(len(clips),voices)
            for ident in ids:
                node=nodes[ident]
                self.assertEqual(self.score['review_routes'][node['id']]['day'],day,node['id'])
            for clip in clips:self.assertTrue((BASE/f'assets/audio/voice-{clip}.ogg').is_file())

    def test_dates_do_not_invent_calendars_or_extend_into_the_later_dream(self):
        steps=[s for s in self.score['steps'] if s['source']['file']=='seen7500.ss']
        dates=[s for s in steps if s['kind']=='chapter']
        self.assertEqual([s['source']['line'] for s in dates],[1664,2132,3621,4106])
        self.assertEqual([s['date'].split(' · ')[0] for s in dates],[f'4月{d}日' for d in range(22,26)])
        self.assertFalse(any(s['kind']=='calendar_start' for s in steps))
        self.assertEqual(max(s['source']['line'] for s in steps),4385)
        self.assertNotIn('misae.10014770',{n['id'] for n in self.story['nodes']})
        self.assertTrue({'misae.10014620','misae.10014760'}<=set(self.score['terminal_messages']))
        self.assertNotIn('misae.10006200',self.score['terminal_messages'])

    def test_published_messages_and_old_boundary_event_ordinals_remain_available(self):
        old=read('assets/direction/opening-april25-before-misae-v5.json')
        self.assertTrue({s['node_id'] for s in old['steps'] if s['kind']=='message'}<=
                        {n['id'] for n in self.story['nodes']})
        current=[s for s in self.score['steps'] if s['source']==dict(file='seen7500.ss',line=1661)]
        previous=[s for s in old['steps'] if s['source']==dict(file='seen7500.ss',line=1661)]
        self.assertEqual([s['kind'] for s in current],[s['kind'] for s in previous])
        index=self.score['steps'].index(current[-1])
        self.assertEqual(current[-1]['target'],index+1)
        self.assertEqual(self.score['steps'][index+1]['source'],dict(file='seen7500.ss',line=1664))
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']=='03e21f6c10bf3316')
        self.assertEqual(revision['finished_cursors']['misae.10006200'],index+1)

    def test_new_date_anchors_are_reachable_from_the_matching_daily_hub(self):
        scenes=read('assets/story/timeline-scenes.json')['scenes']
        checkpoints=read('assets/story/checkpoints.json')
        for day in range(22,26):
            local=[s for s in scenes if s['script']=='seen7500' and s['date']==f'04{day}']
            self.assertTrue(local)
            for scene in local:
                self.assertTrue(any(e['node_id']==scene['entry_message'] and e['group']==day-12 for e in checkpoints))

if __name__=='__main__':unittest.main()
