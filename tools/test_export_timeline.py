import copy
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from compile_chapters import Compiler, BASE, condition, evaluate
from april30 import build_chapter
from export_timeline import build_timeline, choice_id, option_id, json_text, validate_timeline


def route_events(score, route, target):
    """Walk the production score; the timeline itself does not execute it."""
    flags, choices = route['initial_flags'].copy(), iter(route['choices'])
    pc, stack, day = 0, [], 14
    for _ in range(len(score['steps'])*2):
        if pc == len(score['steps']): return
        step=score['steps'][pc];pc+=1;kind=step['kind']
        if kind=='message':
            yield step['node_id'], None, day
            if step['node_id']==target and day==route['day']:return
        elif kind=='chapter':day=int(step['date'].split('月')[1].split('日')[0])
        elif kind=='calendar_start':day=int(step['id'][-2:])
        elif kind=='branch':
            if not condition(step,flags):pc=step['false_target']
        elif kind=='goto':pc=step['target']
        elif kind=='call' and 'target' in step:stack.append(pc);pc=step['target']
        elif kind=='return' and stack:pc=stack.pop()
        elif kind=='assign':flags[step['variable']]=evaluate(step['value'],flags)
        elif kind=='combo':
            from chapter_combo import apply
            apply(flags,step['action'])
        elif kind=='choice':
            selected=next(choices,None)
            if selected is None:return
            flags[step['variable']]=selected
            yield choice_id(step), option_id(step['source']['file'].removesuffix('.ss'),step['options'][selected]['text_id']), day
    raise AssertionError('Production route did not reach its destination')


from chapter_test_fixture import fixture_reader
read = fixture_reader('april30')

class TimelineTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.compiler=Compiler()
        cls.story,cls.score,cls.links=build_chapter(cls.compiler)
        cls.metadata=read('assets/story/timeline-scenes.json')
        cls.timeline=build_timeline(cls.story,cls.score,cls.metadata,cls.links)

    def test_catalog_contains_only_navigation_points_and_all_choices(self):
        timeline=self.timeline
        self.assertEqual({n['kind'] for n in timeline['nodes']},{'scene','choice'})
        self.assertEqual(sum(n['kind']=='choice' for n in timeline['nodes']),234)
        self.assertEqual(sum(len(n.get('options',[])) for n in timeline['nodes']),519)
        self.assertLess(len(json_text(timeline).encode()),len(timeline['nodes'])*800)
        for node in timeline['nodes']:
            self.assertNotIn('operations',node)
            self.assertNotIn('condition',node)
        for obsolete in ['bindings','events','messages','coverage','semantics']:
            self.assertNotIn(obsolete,timeline)
        validate_timeline(timeline,self.story,self.score,self.metadata)

    def test_fuko_daily_skill_menus_keep_distinct_source_owners_with_shared_text_ids(self):
        menus=[s for s in self.score['steps'] if s['kind']=='choice' and any(o.get('level_variable') for o in s['options'])]
        self.assertEqual({s['source']['file'] for s in menus},{f'seen100{n}.ss' for n in [2,3,4,5,6,8,9]})
        exported={n['id']:n for n in self.timeline['nodes'] if n['kind']=='choice'}
        messages={n['id']:n for n in self.story['nodes']}
        for menu in menus:
            node=exported[choice_id(menu)]
            for owner in node.get('entry_messages',[node['entry_message']]):
                self.assertEqual(messages[owner]['source']['scene']+'.ss',menu['source']['file'])
            self.assertEqual({o['id'] for o in node['options']},{option_id(menu['source']['file'][:-3],o['text_id']) for o in menu['options']})

    def test_every_review_route_follows_the_compact_connections(self):
        entries={n['entry_message']:n['id'] for n in self.timeline['nodes'] if n['kind']=='scene'}
        choices={n['id'] for n in self.timeline['nodes'] if n['kind']=='choice'}
        links={(l['source'],l['target'],l.get('option_id')) for l in self.timeline['links']}
        routes=list(self.score['review_routes'].items())
        routes += [(key.split(':',1)[1],route) for key,route in self.score['dated_review_routes'].items()]
        groups={}
        for target,route in routes:
            key=(tuple(sorted(route['initial_flags'].items())),tuple(route['choices']))
            groups.setdefault(key,set()).add((target,route['day']))
        for (flags,inputs),needed in groups.items():
            current,pending=None,None
            route=dict(initial_flags=dict(flags),choices=inputs,day=0)
            for ident,selected,day in route_events(self.score,route,None):
                needed.discard((ident,day))
                node=ident if ident in choices else entries.get(ident)
                if node is None:continue
                if current is not None:self.assertIn((current,node,pending),links)
                else:self.assertEqual(node,self.timeline['entry_node'])
                current,pending=node,selected
                if not needed:break
            self.assertFalse(needed, sorted(needed)[:5])

    def test_shared_yukine_navigation_uses_each_entrys_executed_dates(self):
        nodes={n['entry_message']:n for n in self.timeline['nodes'] if n['kind']=='scene'}
        shared=nodes['chapter5.yukine.08000010']
        self.assertEqual(shared['date'],'0418')
        self.assertEqual(shared['dates'],['0418','0419'])
        for ident in ['chapter5.yukine.08000240','chapter5.yukine.08002150']:
            self.assertEqual(nodes[ident]['date'],'0418')
            self.assertNotIn('dates',nodes[ident])
        changed=copy.deepcopy(self.timeline)
        next(n for n in changed['nodes'] if n['entry_message']=='chapter5.yukine.08002150')['dates']=['0418','0419']
        with self.assertRaisesRegex(AssertionError,'Incorrect navigation dates'):
            validate_timeline(changed,self.story,self.score,self.metadata)

    def test_shared_kotomi_event_keeps_both_real_continuations(self):
        nodes={n['id']:n for n in self.timeline['nodes']}
        links=self.timeline['links']
        entry=next(n['id'] for n in nodes.values() if n['entry_message']=='chapter2.kotomi.03000010')
        calls=[l for l in links if l['target']==entry and 'option_id' in l]
        self.assertEqual(len(calls),3)
        self.assertNotEqual(calls[0]['source'],calls[1]['source'])
        leave=next(n['id'] for n in nodes.values() if n['entry_message']=='chapter2.kotomi.03002000')
        targets={nodes[l['target']]['entry_message'] for l in links if l['source']==leave}
        self.assertTrue({'chapter2.04890','chapter2.06400'} <= targets)
        self.assertTrue(any(t.startswith('chapter3.') for t in targets))

    def test_ids_and_links_survive_line_and_program_counter_changes(self):
        story,score=copy.deepcopy(self.story),copy.deepcopy(self.score)
        for message in story['nodes']:message['source']['line']+=500
        for step in score['steps']:
            step['source']['line']+=500
            if 'target' in step:step['target']+=1
            if 'false_target' in step:step['false_target']+=1
        score['steps'].insert(0,dict(kind='wait',duration_ms=17,interruptible=True,source=dict(file='seen0414.ss',line=1)))
        changed=build_timeline(story,score,self.metadata,self.links)
        self.assertEqual(changed['nodes'],self.timeline['nodes'])
        self.assertEqual(changed['links'],self.timeline['links'])
        self.assertNotEqual(changed['inputs'],self.timeline['inputs'])

    def test_compiled_output_is_reproducible(self):
        expected=read('assets/story/timeline.json')
        self.assertEqual({k:v for k,v in expected.items() if k!='inputs'},
                         {k:v for k,v in self.timeline.items() if k!='inputs'})
        validate_timeline(self.timeline,self.story,self.score,self.metadata)

    def test_ci_check_needs_only_public_data_and_detects_stale_inputs(self):
        with tempfile.TemporaryDirectory(prefix='clannad-timeline-ci-') as root:
            root=Path(root);(root/'tools').mkdir()
            shutil.copyfile(BASE/'tools/export_timeline.py',root/'tools/export_timeline.py')
            shutil.copyfile(BASE/'tools/chapter_dates.py',root/'tools/chapter_dates.py')
            files={'assets/story/timeline.json':self.timeline,'assets/story/opening.json':self.story,
                   'assets/direction/opening.json':self.score,'assets/story/timeline-scenes.json':self.metadata}
            for name,data in files.items():
                path=root/name;path.parent.mkdir(parents=True,exist_ok=True);path.write_text(json_text(data))
            command=[sys.executable,str(root/'tools/export_timeline.py'),'--check']
            result=subprocess.run(command,cwd=root,capture_output=True,text=True)
            self.assertEqual(result.returncode,0,result.stderr)
            self.assertFalse((root/'docs').exists())
            meta=copy.deepcopy(self.metadata);meta['scenes'][0]['title']='Changed title'
            (root/'assets/story/timeline-scenes.json').write_text(json_text(meta))
            result=subprocess.run(command,cwd=root,capture_output=True,text=True)
            self.assertNotEqual(result.returncode,0)
            self.assertIn('stale',result.stderr)


if __name__=='__main__':unittest.main()
