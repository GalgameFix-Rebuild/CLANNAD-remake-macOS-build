"""Incremental checks for May 1–2 and their April 30 continuation boundary."""
import hashlib,json,re,unittest
from pathlib import Path
from collections import Counter
from may01_02 import BASE,BASE_SCORE,BASE_STORY,NEW_SCENES,RANGES,APRIL30_FINGERPRINT
from chapter_dates import parse_id,date_id

def read(path):return json.loads((BASE/path).read_text())
def sha(path):return hashlib.sha256((BASE/path).read_bytes()).hexdigest()

class May01And02Tests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.old=json.loads(BASE_SCORE.read_text());cls.score=read('assets/direction/opening.json');cls.story=read('assets/story/opening.json')
        cls.added=cls.score['steps'][len(cls.old['steps']):];cls.ids={s['node_id'] for s in cls.added if s['kind']=='message'}

    def test_exact_source_span_and_official_translation(self):
        from compile_chapters import tokens,message_id
        expected=set();nodes={n['id']:n for n in self.story['nodes']}
        for script in NEW_SCENES+list(RANGES):
            lo,hi=RANGES.get(script,(1,100000));rows={r['text_id']:r for r in read(f'reference/original/scripts/dialogue-zh/{script}.json')['dialogue']}
            for line,text in tokens(script,lo,hi):
                if script=='seen5430' and (2845<=line<=2873 or 2937<=line<=2955):continue
                m=re.search(r'@mes\(\s*(\d+)',text)
                if not m:continue
                ident=int(m[1])
                if script=='seen6502' and ident in [18121040,18121050]:continue
                id=message_id(script,ident);expected.add(id);self.assertEqual(nodes[id]['text'],rows[ident]['chinese'])
        self.assertEqual(expected,self.ids);self.assertEqual(len(expected),5970)
        self.assertTrue(expected<=self.score['review_routes'].keys())
        self.assertEqual(Counter(s['kind'] for s in self.added)['choice'],7)
        self.assertEqual(sum(len(s['options']) for s in self.added if s['kind']=='choice'),15)
        self.assertFalse(any(n.get('placeholder') for n in self.story['nodes']))

    def test_previous_events_and_finished_save_interfaces(self):
        for old,new in zip(self.old['steps'],self.score['steps']):
            expected=dict(old)
            if old['kind']=='goto' and old['target']==len(self.old['steps']):expected['target']=new['target']
            self.assertEqual(expected,new)
        revision=next(r for r in self.score['compatible_revisions'] if r['fingerprint']==APRIL30_FINGERPRINT)
        self.assertEqual(revision['identity_through'],104095);self.assertEqual(len(revision['finished_cursors']),18)
        self.assertEqual(set(revision['finished_cursors']),set(self.old['terminal_messages'])-set(self.score['terminal_messages']))
        previous={n['id']:n for n in json.loads(BASE_STORY.read_text())['nodes']}
        for n in self.story['nodes']:
            if n['id'] in previous:
                for field in ['text','speaker','source','background','portraits','music_resource']:
                    self.assertEqual(n.get(field),previous[n['id']].get(field))

    def test_month_boundary_hidden_days_and_future_stops(self):
        calendars=[s for s in self.added if s['kind']=='calendar_start'];self.assertEqual(len(calendars),13)
        self.assertEqual(Counter(s['id'] for s in calendars),{'0501':7,'0502':6})
        for s in calendars:
            d=parse_id(s['id']);self.assertEqual(date_id(d),s['id'])
            self.assertEqual(s['illustration'],'SCLAP03' if d==31 else 'SCLAP04')
            self.assertEqual(s['label'],'5月1日（周四）' if d==31 else '5月2日（周五）')
            self.assertEqual(s['date_resource'],'SCLA'+s['id']+'_ZH')
        self.assertFalse(any(s['source']['file']=='seen5430.ss' for s in calendars))
        for s in self.added:
            f,line=s['source']['file'],s['source']['line']
            if f=='seen5430.ss' and s['kind']!='goto':self.assertFalse(2845<=line<=2873 or 2937<=line<=2955)
            if f=='seen6445.ss':self.assertLessEqual(line,391)
            if f=='seen6900.ss':self.assertTrue(859<=line<=992)
        self.assertFalse(any(s['kind']=='fantasy_title' and s.get('number')==8 for s in self.added))
        ends={s.get('next_scene') for s in self.added if s['kind']=='goto' and s['target']==len(self.score['steps'])}
        self.assertEqual(ends,{'seen1503','seen2503','seen3503','seen4503','seen6503','seen6445:0506','seen5430:0503','seen7400:ending'})

    def test_new_timeline_and_navigation(self):
        from export_timeline import validate_timeline,message_dates
        meta=read('assets/story/timeline-scenes.json');timeline=read('assets/story/timeline.json')
        validate_timeline(timeline,self.story,self.score,meta)
        scope=read('assets/story/may01-02-scope.json');count=scope['previous_scene_anchors']
        prefix=(json.dumps(meta['scenes'][:count],ensure_ascii=False,indent=2)+'\n').encode()
        self.assertEqual(hashlib.sha256(prefix).hexdigest(),scope['previous_scene_anchors_canonical_sha256'])
        self.assertEqual(len(meta['scenes'])-count,119)
        self.assertTrue(all(s['date'] in ['0501','0502'] for s in meta['scenes'][count:]))
        prior=read('assets/story/timeline-april30-complete-v5.json')
        self.assertTrue({n['id'] for n in prior['nodes']}<={n['id'] for n in timeline['nodes']})
        entries=read('assets/story/checkpoints.json')
        for group,date in [(19,'0501'),(20,'0502')]:
            daily=[e for e in entries if e['group']==group];self.assertEqual(len(daily),71)
            self.assertEqual(daily[0]['calendar'],date);self.assertTrue(all(e['node_id'] in self.ids for e in daily))
        dates=message_dates(self.score)
        self.assertTrue(all(dates[id]<= {'0501','0502'} for id in self.ids))
        self.assertTrue(any(n.get('title','').startswith('幻想世界 VIII') for n in timeline['nodes'] if n.get('date')=='0502'))

    def test_new_art_bytes_inputs_and_original_audio(self):
        manifest=read('assets/art/chapter-provenance.json');scope=read('assets/story/may01-02-scope.json')
        old=manifest[:scope['previous_art_count']]
        self.assertEqual(hashlib.sha256((json.dumps(old,ensure_ascii=False,indent=2)+'\n').encode()).hexdigest(),scope['previous_art_canonical_sha256'])
        new_resources={r['resource'] for r in read('assets/art/may01-02/provenance.json')['assets']}
        rows=[r for r in manifest if r['resource'] in new_resources];self.assertEqual(len(rows),39)
        for r in rows:
            self.assertEqual(sha(r['output']),r['sha256'])
            source=Path(r['generated_source'])
            if source.is_file():self.assertEqual((BASE/r['output']).read_bytes(),source.read_bytes())
            for ref in r['reference_inputs']:self.assertEqual(sha(ref['path']),ref['sha256'])
        before={s['clip_id'] for s in self.old['steps'] if s['kind']=='voice'}
        voices={s['clip_id'] for s in self.added if s['kind']=='voice'}-before;self.assertEqual(len(voices),2616)
        audio={r['output']:r for r in read('assets/audio/provenance.json')}
        for ident in voices:
            path=f'assets/audio/voice-{ident}.ogg';r=audio[path];self.assertEqual(sha(path),r['sha256']);self.assertEqual((BASE/path).read_bytes(),(BASE/r['decoded_source']).read_bytes())
        for s in self.added:
            if s['kind'] in ['sound','ambient']:self.assertTrue((BASE/f"assets/audio/effect-{s['resource']}.wav").is_file())
        movie=read('assets/cinematics/provenance.json');self.assertEqual(len(movie['frames']),4566)
        for r in movie['credits']:self.assertEqual(sha(r['path']),sha(r['source']))

    def test_original_op_credits_and_light_gain_control_flow(self):
        movies=[s for s in self.added if s['kind']=='movie'];self.assertEqual(len(movies),4)
        waits=[s for s in self.added if s['kind']=='wait' and s['duration_ms']==152818]
        self.assertEqual([s['interruptible'] for s in waits],[False,True])
        self.assertEqual(sum(s['kind']=='route_credits' for s in self.added),2)
        self.assertEqual(sum(s['kind']=='light_gain' for s in self.added),2)
        self.assertTrue(any(s['kind']=='assign' and s['variable']=='@春原・芽衣シナリオをクリアした' and s['value']=={'literal':1} for s in self.added))

if __name__=='__main__':unittest.main()
