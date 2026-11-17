"""Compare conditional liveness against complete concrete execution."""
import itertools
import random
import unittest
from chapter_flow import ConditionalLiveness
from compile_chapters import condition,evaluate


def observed(steps,initial,specialize):
    flow=ConditionalLiveness(steps,condition,selectors=['a','b','c'])
    work=[(0,initial.copy(),(),None,None)];visited=set();messages=set();links=set()
    while work:
        pc,flags,stack,previous,pending=work.pop()
        if pc>=len(steps):continue
        s=steps[pc];kind=s['kind']
        if specialize:
            mask=flow.mask(pc,flags)
            variables=tuple(flags.get(v,0) for v,bit in sorted(flow.bits.items()) if bit&mask)
            key=(pc,mask,variables,stack,previous,pending)
        else:key=(pc,tuple(sorted((v,flags.get(v,0)) for v in flow.bits)),stack,previous,pending)
        if key in visited:continue
        visited.add(key);following=pc+1
        if kind=='branch':
            if not condition(s,flags):following=s['false_target']
        elif kind=='goto':following=s['target']
        elif kind=='assign':flags[s['variable']]=evaluate(s['value'],flags)
        elif kind=='call' and 'target' in s:stack=stack+(following,);following=s['target']
        elif kind=='return' and stack:following,stack=stack[-1],stack[:-1]
        elif kind=='choice':
            for i in range(len(s['options'])):
                f=flags.copy();f[s['variable']]=i
                work.append((following,f,stack,previous,(pc,i)))
            continue
        elif kind=='message':
            ident=s['node_id'];messages.add(ident)
            if previous:links.add((previous,ident,pending))
            previous,pending=ident,None
        work.append((following,flags,stack,previous,pending))
    return messages,links


def source(steps):
    for s in steps:s.setdefault('source',dict(file='fixture.ss',line=1))
    return steps


class ConditionalLivenessTests(unittest.TestCase):
    def test_immutable_selector_eliminates_only_the_impossible_arm(self):
        steps=source([
            dict(kind='branch',left=dict(variable='a'),op='==',right=dict(literal=0),false_target=3),
            dict(kind='branch',left=dict(variable='b'),op='==',right=dict(literal=1),false_target=5),
            dict(kind='goto',target=5),
            dict(kind='branch',left=dict(variable='c'),op='==',right=dict(literal=1),false_target=5),
            dict(kind='goto',target=5),
        ])
        f=ConditionalLiveness(steps,condition,selectors=['a'])
        a=f.mask(0,{'a':0});b=f.mask(0,{'a':1})
        self.assertTrue(a&f.bits['a']);self.assertTrue(b&f.bits['a'])
        self.assertTrue(a&f.bits['b']);self.assertFalse(a&f.bits['c'])
        self.assertTrue(b&f.bits['c']);self.assertFalse(b&f.bits['b'])

    def test_future_assignment_in_a_called_function_prevents_specialization(self):
        steps=source([
            dict(kind='call',target=5),
            dict(kind='branch',left=dict(variable='a'),op='==',right=dict(literal=0),false_target=4),
            dict(kind='message',node_id='wrong'),dict(kind='goto',target=7),
            dict(kind='message',node_id='right'),
            dict(kind='assign',variable='a',value=dict(literal=1)),dict(kind='return'),
        ])
        f=ConditionalLiveness(steps,condition,selectors=['a'])
        self.assertEqual(f.frozen[0]&f.bits['a'],0)
        self.assertEqual(observed(steps,{},True),observed(steps,{},False))
        self.assertEqual(observed(steps,{},True)[0],{'right'})

    def test_a_changing_selector_in_a_loop_keeps_both_visits(self):
        steps=source([
            dict(kind='branch',left=dict(variable='a'),op='==',right=dict(literal=0),false_target=4),
            dict(kind='message',node_id='first'),
            dict(kind='assign',variable='a',value=dict(literal=1)),dict(kind='goto',target=0),
            dict(kind='message',node_id='second'),
        ])
        self.assertEqual(observed(steps,{},True),observed(steps,{},False))
        self.assertEqual(observed(steps,{},True)[0],{'first','second'})

    def test_random_branching_scores_preserve_every_message_and_dated_choice_edge(self):
        for seed in range(30):
            rng=random.Random(seed);steps=[]
            for i in range(24):
                k=rng.choice(['message','assign','branch','choice'])
                v=rng.choice(['a','b','c','x'])
                if k=='message':s=dict(kind=k,node_id=f'm{i}')
                elif k=='assign':s=dict(kind=k,variable=v,value=dict(literal=rng.randrange(2)))
                elif k=='choice':s=dict(kind=k,variable=v,options=[dict(text='yes'),dict(text='no')])
                else:s=dict(kind=k,left=dict(variable=v),op='==',right=dict(literal=rng.randrange(2)),false_target=rng.randrange(i+1,25))
                steps.append(s)
            source(steps)
            for a,b in itertools.product(range(2),repeat=2):
                initial=dict(a=a,b=b)
                with self.subTest(seed=seed,a=a,b=b):self.assertEqual(observed(steps,initial,True),observed(steps,initial,False))

if __name__=='__main__':unittest.main()
