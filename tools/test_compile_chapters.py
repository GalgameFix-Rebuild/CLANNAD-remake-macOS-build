import itertools
import json
import unittest
from compile_chapters import Compiler, SCENES, SOURCE_RANGES, BASE, condition, evaluate, tokens

from chapter_test_fixture import fixture_reader
read = fixture_reader('april28')

class ChapterCompilerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        from april28 import build_chapter,NEW_SCENES
        cls.compiler=Compiler();cls.story,cls.score,_=build_chapter(cls.compiler)
        for scene in NEW_SCENES:
            cls.compiler.rows[scene]={r['text_id']:r for r in json.loads((BASE/f'reference/original/scripts/dialogue-zh/{scene}.json').read_text())['dialogue']}

    def test_complete_source_messages_and_exact_localization(self):
        import re
        excluded={(r['source']['scene'],r['source']['text_id']) for r in self.score['coverage']['excluded_source_messages']}
        expected=[]
        from april28 import NEW_SCENES
        for s in dict.fromkeys([*SCENES,*NEW_SCENES]):
            ranges=[(222,99999)] if s=='seen0414' else [(38,143),(239,275),(281,375)] if s=='seen0001' else SOURCE_RANGES.get(s,[(1,99999)])
            if s=='seen6900':ranges=[(79,853)]
            if s=='seen7400':ranges=[(1,8879)]
            if s=='seen0001':ranges += [(168,233)]
            for first,last in ranges:
                for _,text in tokens(s,first,last):
                    m=re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)',text)
                    if m and (s,int(m[1])) not in excluded:expected.append((s,int(m[1])))
        actual=[]
        for node in self.story['nodes'][89:]:
            for part in node.get('parallel',[node]):
                s=part['source']['scene'];ident=part['source']['text_id'];actual.append((s,ident))
                row=self.compiler.rows[s].get(ident)
                self.assertEqual(part['text'],row['chinese'] if row else self.compiler.translations[ident])
        self.assertCountEqual(actual,expected)
        self.assertEqual(len(self.story['nodes']),42033)
        self.assertEqual(len(self.score['coverage']['excluded_source_messages']),96)

    def test_prefix_direction_and_dialogue_remain_reviewed(self):
        prefix=json.loads((BASE/'assets/direction/prologue.json').read_text())['steps']
        self.assertEqual(self.score['steps'][:len(prefix)],prefix)
        old=json.loads((BASE/'assets/story/prologue.json').read_text())['nodes']
        for a,b in zip(old,self.story['nodes']):
            for key in ['id','text','speaker','voice','scene','credit','source']:
                self.assertEqual(a.get(key),b.get(key))

    def test_both_choice_results_and_seven_rap_variants_reachable(self):
        routes=self.score['review_routes']
        for i,id in enumerate([2610,2650,2700,2740,2770,2810,2860],1):
            route=routes[f'chapter1.{id:05d}']
            self.assertEqual(route,dict(initial_flags={'@ラップ回数':i},choices=[0,1],day=14))
        self.assertEqual(routes['chapter1.02970']['choices'],[1])
        self.assertEqual(routes['chapter2.ryou.02002480']['choices'][-1],0)
        self.assertEqual(routes['chapter2.ryou.02003200']['choices'][-1],1)
        by_id={n['id']:n for n in self.story['nodes']}
        self.assertEqual([c['target'] for c in by_id['chapter1.02390']['choices']],
                         ['chapter1.02440','chapter1.02970'])
        self.assertEqual([c['target'] for c in by_id['chapter2.ryou.02002430']['choices']],
                         ['chapter2.ryou.02002480','chapter2.ryou.02003180'])

    def test_existing_export_is_reproducible_and_assets_present(self):
        from april28 import build_chapter
        story,score,_=build_chapter(Compiler())
        self.assertEqual(story,read('assets/story/opening.json'))
        self.assertEqual(score,read('assets/direction/opening.json'))
        from pathlib import Path
        assets={p.stem for d in ['chapter-one','chapter-two','april16-18','april19-21','april22','april23-25','april26','april27','april28'] for p in (BASE/'assets/art'/d).glob('*.png')}
        import re
        declared=re.search(r'const SCENE_RESOURCES:.*?= &\[(.*?)\];',(BASE/'src/direction.rs').read_text(),re.S)[1]
        builtins=set(re.findall(r'"([^"]+)"',declared))|{'CURRENT'}
        for node in self.story['nodes']:
            self.assertIn(node['background'],assets|builtins,node['id'])
        for step in self.score['steps']:
            if step['kind'] in ['prepare_scene','scene']:
                self.assertIn(step['resource'],assets|builtins,step['source'])
            for p in step.get('portraits',[]):self.assertTrue(p in assets or p.startswith('FGMS'))
            if step['kind']=='voice':self.assertTrue((BASE/f"assets/audio/voice-{step['clip_id']}.ogg").is_file())
        by_id={n['id']:n for n in self.story['nodes']}
        art_entries=read('assets/story/art-review-checkpoints.json')
        checkpoints=read('assets/story/checkpoints.json')
        for entry in art_entries:
            self.assertIn(entry,checkpoints)
            node=by_id[entry['node_id']]
            self.assertIn(entry['resource'],[node.get('background'),*node.get('portraits',[])])
            self.assertIn(entry['node_id'],self.score['review_routes'])

    def test_multiline_calendar_macro_expands_into_full_visual_sequence(self):
        from parse_opening_direction import cleaned_lines
        inc=cleaned_lines('_CL_forCLANNAD.inc')
        index=next(i for i,(_,t) in enumerate(inc) if '@カレンダー' in t)
        self.assertIn('savepoint',inc[index][1])
        self.assertEqual(inc[index+1][1],'$calendar')
        starts=[i for i,s in enumerate(self.score['steps']) if s['kind']=='calendar_start']
        self.assertEqual(len(starts),39)
        self.assertEqual({self.score['steps'][i]['id'] for i in starts},{f'04{day}' for day in range(14,29)})
        for i in starts:
            ident=self.score['steps'][i]['id']
            block=self.score['steps'][i:i+7]
            self.assertEqual(block[0]['id'],ident)
            self.assertEqual(block[0]['date_resource'],'SCLA'+ident+'_ZH')
            self.assertEqual([s['duration_ms'] for s in block if s['kind']=='wait'],[1000,1000,800,2000])
            self.assertTrue(all(s.get('interruptible',True) for s in block))
            self.assertTrue(all(s['source']==block[0]['source'] for s in block))

    def test_daily_checkpoints_have_replay_routes_for_the_selected_day(self):
        checkpoints=read('assets/story/checkpoints.json')
        for entry in checkpoints:
            group=entry['group']
            day=14+group if group<=4 else 12+group if group>=7 else None
            if day is None or entry.get('calendar'):continue
            ident=entry['node_id']
            route=self.score['dated_review_routes'].get(f'{day}:{ident}',self.score['review_routes'][ident])
            self.assertEqual(route['day'],day,entry)
        april19={e['node_id'] for e in checkpoints if e['group']==7}
        self.assertIn('chapter5.yukine.08000010',april19)
        self.assertNotIn('chapter5.yukine.08000240',april19)
        self.assertNotIn('chapter5.yukine.08002150',april19)

    def test_legacy_cursor_mapping_preserves_source_events_after_insertions(self):
        records=json.loads((BASE/'assets/direction/legacy-v5-fingerprints.json').read_text())
        revisions={r['fingerprint']:r for r in self.score['compatible_revisions']}
        for record in records:
            revision=revisions[record['fingerprint']]
            old=json.loads((BASE/'assets/direction'/record['baseline']).read_text())
            for i,step in enumerate(old['steps'],1):
                cursor=revision['cursors'][i]
                self.assertEqual(self.score['steps'][cursor-1]['source'],step['source'])
        self.assertTrue(set(r['fingerprint'] for r in records) <= revisions.keys())

    def test_shared_kotomi_calls_and_early_tomoyo_returns_are_real_control_flow(self):
        steps=self.score['steps']
        calls=[s for s in steps if s['kind']=='call' and s.get('scene_file')=='seen4415']
        self.assertEqual(len(calls),3)
        self.assertEqual(calls[0]['target'],calls[1]['target'])
        self.assertEqual(steps[calls[0]['target']]['source']['file'],'seen4415.ss')
        self.assertEqual(sum(s['kind']=='return' and s['source']['file']=='seen2415.ss' for s in steps),3)
        end=next(s for s in steps if s.get('next_scene')=='seen0428')
        self.assertEqual(steps[end['target']]['source']['file'],'seen0428.ss')
        self.assertIn('seen0418.ss',{s['source']['file'] for s in steps})
        self.assertIn('seen0421.ss',{s['source']['file'] for s in steps})
        self.assertNotIn('seen0427.ss',{s['source']['file'] for s in steps})

    def test_new_shared_routes_keep_source_day_boundaries_and_rain_commands(self):
        steps=self.score['steps']
        for script,last in [('seen6900',853),('seen7100',1595),('seen7500',4385),('seen7600',2146),('seen7400',8879)]:
            self.assertLessEqual(max(s['source']['line'] for s in steps if s['source']['file']==script+'.ss'),last)
        self.assertTrue(any(s.get('next_scene')=='seen7500:bounded-end' and s['target']==len(steps) for s in steps))
        self.assertEqual(sum(s['kind']=='ambient' and s['resource']=='AME' for s in steps),5)
        self.assertEqual(sum(s['kind']=='ambient_fade' for s in steps),7)
        self.assertEqual({s['gan_set'] for s in steps if s['kind']=='botan'},{0,1,6,7,8,9,10,11})
        self.assertTrue(any(s['kind']=='fantasy_title' and s['number']==3 for s in steps))
        self.assertTrue(any(s['kind']=='sound' and s['resource']=='BUNG' for s in steps))

    def test_source_timed_effects_and_persistent_day_flags_are_retained(self):
        steps=self.score['steps']
        self.assertEqual([s['delay_ms'] for s in steps if s['kind']=='portrait_schedule'],[1028,2298,1660,700,4232,655,1400,524,2310])
        self.assertTrue(any(s['kind']=='prepare_scene' and s.get('filter_mode')=='sepia' and s['resource']=='BG046' for s in steps))
        self.assertEqual(sum(s['kind']=='portrait_motion' and s['motion']=='drag' and s['source']['file']=='seen0415.ss' for s in steps),2)
        self.assertTrue(any(s['kind']=='assign' and s['variable']=='@ことみ感情度フラグ' and s['value'].get('offset')==1 for s in steps))

    def test_full_coverage_includes_prefix_and_source_scaled_emphasis(self):
        covered={(r['source']['file'],r['source']['line'])
                 for r in self.score['coverage']['active_source_lines']}
        self.assertIn(('seen0414.ss',21),covered)
        self.assertIn(('seen6900.ss',17),covered)
        by_id={n['id']:n for n in self.story['nodes']}
        for ident in ['chapter1.01450','chapter1.01710']:
            self.assertEqual(by_id[ident]['text_size'],41*0.75)

if __name__=='__main__':unittest.main()
