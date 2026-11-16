"""Mutation checks: the independent ledger must reject silent cue omissions."""
import copy
import json
import unittest
from audit_chapter_one import BASE, audit


class ChapterAuditTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.score=json.loads((BASE/'assets/direction/opening.json').read_text())
        cls.story=json.loads((BASE/'assets/story/opening.json').read_text())

    def changed(self,kind):
        score=copy.deepcopy(self.score)
        event=next(s for s in score['steps'] if s['kind']==kind)
        return score,event

    def test_source_ledger_covers_full_first_chapter_and_no_later_prologue(self):
        report=audit(self.score,self.story)
        self.assertEqual(report['errors'],[])
        self.assertEqual(report['message_count'],299)
        self.assertFalse(report['native_playthrough_verified'])
        self.assertTrue(all(r['line']<=72 for r in report['source_ledger'] if r['file']=='seen6900.ss'))

    def test_missing_calendar_is_rejected(self):
        score=copy.deepcopy(self.score)
        score['steps']=[s for s in score['steps'] if s['kind']!='calendar_start']
        self.assertTrue(audit(score,self.story)['errors'])

    def test_missing_background_preparation_is_rejected(self):
        score,event=self.changed('prepare_scene')
        event['resource']='AKA'
        self.assertTrue(audit(score,self.story)['errors'])

    def test_wrong_wipe_or_extra_portrait_is_rejected(self):
        for field,value in [('duration_ms',123),('portraits',['CGSH10B'])]:
            score,event=self.changed('scene')
            event[field]=value
            self.assertTrue(audit(score,self.story)['errors'])

    def test_wrong_voice_and_wait_kind_are_rejected(self):
        score,event=self.changed('voice')
        event['voice_id']='999999999'
        self.assertTrue(audit(score,self.story)['errors'])
        score,event=self.changed('wait')
        event['interruptible']=not event['interruptible']
        self.assertTrue(audit(score,self.story)['errors'])

    def test_ignored_date_flag_and_overlarge_emphasis_are_rejected(self):
        score,event=self.changed('assign')
        event['kind']='unsupported'
        self.assertTrue(audit(score,self.story)['errors'])
        story=copy.deepcopy(self.story)
        next(n for n in story['nodes'] if n['id']=='chapter1.01450')['text_size']=36
        self.assertTrue(audit(self.score,story)['errors'])


if __name__=='__main__':unittest.main()
