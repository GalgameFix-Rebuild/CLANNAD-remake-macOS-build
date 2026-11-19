"""Differential checks for the offline Rust traversal and Python reference VM."""
import copy
import json
from pathlib import Path
import random
import unittest
from chapter_explore import explore,explore_native,explore_python

BASE=Path(__file__).resolve().parents[1]

class NativeExplorerTests(unittest.TestCase):
    def test_menu_only_transitions_preserve_both_menus_and_initial_entry(self):
        steps=[dict(kind='message',node_id='owner'),
               dict(kind='choice',variable='pick',options=[dict(text='accept',text_id=11),dict(text='change',text_id=12)]),
               dict(kind='branch',left=dict(variable='pick'),op='==',right=dict(literal=0),false_target=4),
               dict(kind='goto',target=5),
               dict(kind='choice',variable='pick',options=[dict(text='second',text_id=21),dict(text='third',text_id=22)]),
               dict(kind='message',node_id='answer')]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        self.compare(steps,[{}])
        actual=explore(steps,[{}])
        self.assertEqual(actual['menu_entries'],{('owner',1)})
        self.assertEqual(actual['menu_links'],{('owner',12,4)})

    def compare(self,steps,fixtures):
        expected=explore_python(steps,fixtures,conditional=True)
        actual=explore_native(steps,fixtures)
        self.assertEqual(actual,expected)

    def test_fixture_batches_preserve_new_dates_and_integer_boundary_states(self):
        steps=[
            dict(kind='branch',left=dict(variable='a'),op='<',right=dict(literal=11),false_target=3),
            dict(kind='calendar_start',id='0418'),dict(kind='goto',target=4),
            dict(kind='calendar_start',id='0419'),dict(kind='message',node_id='shared'),
            dict(kind='choice',variable='pick',options=[dict(text='first',text_id=20),dict(text='second',text_id=10)]),
            dict(kind='branch',left=dict(variable='pick'),op='==',right=dict(literal=0),false_target=9),
            dict(kind='message',node_id='first'),dict(kind='goto',target=10),
            dict(kind='message',node_id='second'),
        ]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        fixtures=[dict(a=i) for i in range(14)]
        expected=explore_python(steps,fixtures);actual=explore(steps,fixtures)
        for field in ['routes','dated_routes','states','edges','choices_at','choice_targets','message_links','menu_links','menu_entries','terminal_messages']:
            self.assertEqual(actual[field],expected[field],field)
        self.assertEqual(actual['batches'],4)
        self.assertEqual(list(actual['routes']),sorted(actual['routes']))
        self.assertIn('19:shared',actual['dated_routes'])
        self.compare(steps,[dict(a=i) for i in [-2**31,-140,-1,0,1,2,255,256,2**31-1]])

    def test_original_april14_prefix_and_all_rap_fixtures_match_exactly(self):
        score=json.loads((BASE/'assets/direction/opening-april22-complete-v5.json').read_text())
        last=next(i for i,s in enumerate(score['steps']) if s['kind']=='chapter' and s['date'].startswith('4月15日'))
        steps=copy.deepcopy(score['steps'][:last])
        for s in steps:
            for key in ['target','false_target']:
                if key in s and s[key]>=last:
                    s[key]=last
                    if s['kind']=='call':s['kind']='goto'
        self.compare(steps,[{'@ラップ回数':i} for i in range(8)])

    def test_generated_condition_choice_assignment_and_stage_graphs_match(self):
        for seed in range(12):
            rng=random.Random(seed);steps=[]
            for i in range(32):
                kind=rng.choice(['message','assign','branch','choice','scene','prepare_scene','music'])
                variable=rng.choice(['a','b','c','x'])
                if kind=='message':s=dict(kind=kind,node_id=f'm{i}')
                elif kind=='assign':s=dict(kind=kind,variable=variable,value=dict(variable=variable,offset=1) if rng.randrange(3)==0 else dict(literal=rng.randrange(3)))
                elif kind=='branch':s=dict(kind=kind,left=dict(variable=variable),op=rng.choice(['==','!=','>=','<=','>','<']),right=dict(literal=rng.randrange(3)),false_target=rng.randrange(i+1,33))
                elif kind=='choice':s=dict(kind=kind,variable=variable,options=[dict(text=str(n),text_id=100000+seed*1000+i*10+n) for n in range(2)])
                elif kind=='scene':s=dict(kind=kind,resource=rng.choice(['CURRENT','BG011','KURO']),portraits=rng.choice([[],['CGFU10'],['CGKT10B','CGNG30']]),update_background=bool(rng.randrange(2)))
                elif kind=='prepare_scene':s=dict(kind=kind,resource=rng.choice(['BG011','BG021']))
                else:s=dict(kind=kind,resource=rng.choice(['BGM01','BGM26A']))
                s['source']=dict(file='fixture.ss',line=i+1);steps.append(s)
            with self.subTest(seed=seed):self.compare(steps,[{},dict(a=1,b=2)])

    def test_calls_cycles_combo_updates_and_shared_dates_match(self):
        steps=[
            dict(kind='combo',action='start'),dict(kind='combo',action='weak'),
            dict(kind='combo',action='special_b_silent'),
            dict(kind='branch',left=dict(variable='@智代コンボヒット数'),op='==',right=dict(literal=2),false_target=17),
            dict(kind='call',target=15),dict(kind='calendar_start',id='0423'),dict(kind='message',node_id='shared'),
            dict(kind='assign',variable='cycle',value=dict(literal=1)),dict(kind='calendar_start',id='0425'),dict(kind='message',node_id='shared'),
            dict(kind='branch',left=dict(variable='cycle'),op='==',right=dict(literal=1),false_target=14),
            dict(kind='assign',variable='cycle',value=dict(literal=2)),dict(kind='goto',target=8),
            dict(kind='message',node_id='unreachable'),dict(kind='goto',target=17),
            dict(kind='message',node_id='callee'),dict(kind='return'),
        ]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        self.compare(steps,[{}])

    def test_native_immutable_selectors_preserve_all_observations_and_reduce_states(self):
        selector='@２０日ことみルート確定'
        steps=[
            dict(kind='message',node_id='start'),
            dict(kind='choice',variable=selector,options=[dict(text='left',text_id=11),dict(text='right',text_id=12)]),
            dict(kind='message',node_id='profile'),
            dict(kind='choice',variable='a',options=[dict(text='zero',text_id=21),dict(text='one',text_id=22)]),
            dict(kind='message',node_id='joined'),
            dict(kind='branch',left=dict(variable=selector),op='==',right=dict(literal=0),false_target=8),
            dict(kind='message',node_id='left'),dict(kind='goto',target=12),
            dict(kind='branch',left=dict(variable='a'),op='==',right=dict(literal=0),false_target=11),
            dict(kind='message',node_id='right0'),dict(kind='goto',target=12),
            dict(kind='message',node_id='right1'),
        ]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        self.compare(steps,[{}])
        actual=explore_native(steps,[{}]);baseline=explore_python(steps,[{}])
        for field in ['routes','dated_routes','states','edges','choices_at','choice_targets','message_links','menu_links','menu_entries','terminal_messages']:
            self.assertEqual(actual[field],baseline[field],field)
        self.assertLess(actual['explored_states'],baseline['explored_states'])
        self.assertGreater(actual['conditional_liveness_tables'],0)

    def test_future_selector_writes_and_non_boolean_values_keep_all_paths(self):
        selector='@風子と知り合った'
        steps=[
            dict(kind='call',target=5),
            dict(kind='branch',left=dict(variable=selector),op='==',right=dict(literal=2),false_target=4),
            dict(kind='message',node_id='two'),dict(kind='goto',target=7),
            dict(kind='message',node_id='other'),
            dict(kind='assign',variable=selector,value=dict(variable=selector,offset=1)),dict(kind='return'),
        ]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        fixtures=[{selector:n} for n in [-3,0,1,2]]
        actual=explore_native(steps,fixtures);baseline=explore_python(steps,fixtures)
        for field in ['routes','dated_routes','states','edges','choices_at','choice_targets','message_links','menu_links','menu_entries','terminal_messages']:
            self.assertEqual(actual[field],baseline[field],field)

    def test_combined_native_selectors_match_both_reference_models_on_random_graphs(self):
        selectors=['@２０日ことみルート確定','@風子と知り合った']
        for seed in range(12):
            rng=random.Random(100+seed);steps=[dict(kind='message',node_id='start')]
            for i in range(1,30):
                kind=rng.choice(['message','assign','branch','choice','scene','music'])
                variable=rng.choice(selectors+['a','b'])
                if kind=='message':s=dict(kind=kind,node_id=f'm{i}')
                elif kind=='assign':s=dict(kind=kind,variable=variable,value=dict(literal=rng.randrange(2)))
                elif kind=='branch':s=dict(kind=kind,left=dict(variable=variable),op=rng.choice(['==','!=','>=','<=']),right=dict(literal=rng.randrange(2)),false_target=rng.randrange(i+1,31))
                elif kind=='choice':s=dict(kind=kind,variable=variable,options=[dict(text=str(n),text_id=200000+seed*1000+i*10+n) for n in range(2)])
                elif kind=='scene':s=dict(kind=kind,resource=rng.choice(['CURRENT','BG011','KURO']),portraits=rng.choice([[],['CGFU10']]),update_background=bool(rng.randrange(2)))
                else:s=dict(kind=kind,resource=rng.choice(['BGM01','BGM26A']))
                steps.append(s)
            steps.append(dict(kind='message',node_id='last'))
            for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
            fixtures=[{},dict(zip(selectors,[1,0])),dict(zip(selectors,[0,1])),dict(zip(selectors,[1,1]))]
            with self.subTest(seed=seed):
                self.compare(steps,fixtures)
                actual=explore_native(steps,fixtures);baseline=explore_python(steps,fixtures)
                for field in ['routes','dated_routes','states','edges','choices_at','choice_targets','message_links','menu_links','menu_entries','terminal_messages']:
                    self.assertEqual(actual[field],baseline[field],field)

if __name__=='__main__':unittest.main()

class April28IncrementalExplorerTests(unittest.TestCase):
    def test_prefix_projection_retains_new_states_choices_and_entry_witnesses(self):
        # Both prefix backgrounds are replaced before any observed message;
        # historical flags and inherited music still affect the new day.
        steps=[dict(kind='choice',variable='past',options=[dict(text='a',text_id=1),dict(text='b',text_id=2)]),
               dict(kind='branch',left=dict(variable='past'),op='==',right=dict(literal=0),false_target=5),
               dict(kind='music',resource='BGM01'),dict(kind='message',node_id='before-a'),dict(kind='goto',target=7),
               dict(kind='music',resource='BGM02A'),dict(kind='message',node_id='before-b'),
               dict(kind='chapter',date='4月28日 · 第十五章'),dict(kind='scene',resource='BG021',portraits=[]),
               dict(kind='message',node_id='new'),dict(kind='choice',variable='new-pick',options=[dict(text='a',text_id=3),dict(text='b',text_id=4)]),
               dict(kind='branch',left=dict(variable='new-pick'),op='==',right=dict(literal=0),false_target=14),
               dict(kind='message',node_id='new-a'),dict(kind='goto',target=15),dict(kind='message',node_id='new-b')]
        for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
        full=explore_native(steps,[{}]);suffix=explore_native(steps,[{}],observe_from=7)
        for field in ['routes','states']:
            self.assertEqual(suffix[field],{k:v for k,v in full[field].items() if k.startswith('new')})
        self.assertEqual(suffix['choice_targets'],{k:v for k,v in full['choice_targets'].items() if k[0]=='new'})
        self.assertEqual(suffix['terminal_messages'],full['terminal_messages'])
        seeds=[dict(flags={'past':1},pc=7,previous='before-b',selected=[1],bg='KURO',prepared=None,portraits=[],music='BGM02A',stack=[],day=14)]
        seeded=explore_native(steps,[{}],observe_from=7,seeds=seeds)
        self.assertEqual(seeded['states']['new']['music'],'BGM02A')
        self.assertEqual(seeded['routes']['new']['choices'],[1])
        self.assertIn(('before-b','new',None),seeded['message_links'])

    def test_projection_preserves_combo_flags_only_when_new_dialogue_reads_them(self):
        for keep_counter in [False,True]:
            steps=[dict(kind='message',node_id='before'),dict(kind='combo',action='start')]
            for i in range(8):
                steps.append(dict(kind='choice',variable=f'choice{i}',options=[dict(text='hit',text_id=10+i*2),dict(text='skip',text_id=11+i*2)]))
                pc=len(steps)
                steps.extend([dict(kind='branch',left=dict(variable=f'choice{i}'),op='==',right=dict(literal=0),false_target=pc+2),dict(kind='combo',action='weak')])
            boundary=len(steps)
            steps.extend([dict(kind='scene',resource='BG021',portraits=[]),dict(kind='music',resource='BGM01'),dict(kind='message',node_id='new')])
            if keep_counter:
                pc=len(steps);steps.extend([dict(kind='branch',left=dict(variable='@智代コンボヒット数'),op='>=',right=dict(literal=3),false_target=pc+3),dict(kind='message',node_id='new-high'),dict(kind='goto',target=pc+4),dict(kind='message',node_id='new-low')])
            for i,s in enumerate(steps):s['source']=dict(file='fixture.ss',line=i+1)
            full=explore_python(steps,[{}]);projected=explore_native(steps,[{}],observe_from=boundary)
            for field in ['routes','states']:
                self.assertEqual(projected[field],{k:v for k,v in full[field].items() if k.startswith('new')})
            if not keep_counter:self.assertLess(projected['explored_states'],full['explored_states'])
