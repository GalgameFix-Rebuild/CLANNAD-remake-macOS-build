"""Compile April 14 in full and April 15's slope + Ryou classroom event.

This is a bounded source compiler, not an arbitrary Siglus VM. Every executed
statement is classified, and every authored branch is explored before export.
The reviewed opening prefix is retained byte-for-byte as a regression fixture.
"""
from __future__ import annotations
import copy
import csv
import itertools
import json
import re
from collections import Counter
from pathlib import Path
from parse_opening_direction import BASE, SOURCE, CONFIG, cleaned_lines, sha

PREFIX_STORY = BASE/'assets/story/prologue.json'
PREFIX_SCORE = BASE/'assets/direction/prologue.json'


def tokens(scene, first=1, last=100000):
    result = []
    for line, text in cleaned_lines(scene+'.ss'):
        if not first <= line <= last or not text: continue
        text = text.replace('＠', '@')
        for token in re.findall(r'[{}]|[^{}]+', text):
            token = token.strip()
            if token: result.append((line, token))
    return result


def value(raw):
    raw = raw.strip()
    return {'variable': raw} if raw.startswith('@') else {'literal': int(raw, 10)}


def evaluate(v, flags):
    return flags.get(v['variable'], 0) if 'variable' in v else v['literal']


def condition(step, flags):
    a, b = evaluate(step['left'], flags), evaluate(step['right'], flags)
    return {'==': a == b, '!=': a != b, '>': a > b, '<': a < b,
            '>=': a >= b, '<=': a <= b}[step['op']]


class Compiler:
    def __init__(self):
        self.story = json.loads(PREFIX_STORY.read_text())
        self.score = json.loads(PREFIX_SCORE.read_text())
        self.nodes = self.story['nodes']
        self.steps = self.score['steps']
        self.background, self.close, self.pending_voice = 'BG011', False, None
        self.calendar_date = 'SDTA0414'
        self.labels, self.fixups = {}, []
        self.coverage = copy.deepcopy(self.score['coverage']['active_source_lines'])
        self.rows = {s: {r['text_id']: r for r in json.loads(
            (BASE/f'reference/original/scripts/dialogue-zh/{s}.json').read_text())['dialogue']}
            for s in ['seen0414', 'seen0415', 'seen3415']}
        self.translations = {}
        self.constants = {}
        for _, text in cleaned_lines('_CL_forCLANNAD.inc'):
            m=re.fullmatch(r'#DEFINE\s+([@＠]\S+)\s+(-?\d+)\s*',text,re.I)
            if m:self.constants[m[1].replace('＠','@')]=int(m[2])
        for file in sorted((BASE/'reference/original/localization').glob('text*.csv')):
            with file.open(encoding='utf-8-sig') as handle:
                for row in csv.reader(handle):
                    if len(row) >= 5 and row[-1].isdigit():
                        self.translations[int(row[-1])] = row[3] or row[2]
        self.music = {}
        for _, text in cleaned_lines('_CL_sys01.inc'):
            m = re.fullmatch(r'#DEFINE\s+([@＠]\S+)\s+(BGM\w+)\s*', text, re.I)
            if m: self.music[m[1].replace('＠', '@')] = m[2].upper()
        self.effects = {}
        for n, text in cleaned_lines('_system_adv.ss'):
            m = re.match(r'case\((\d+)\)\s+\$wipeNo\s*=\s*(\d+)\s+\$time\s*=\s*(\d+)', text, re.I)
            if m: self.effects[int(m[1])] = dict(engine_wipe_id=int(m[2]), duration_ms=int(m[3]),
                                               transition_source={'file':'_system_adv.ss','line':n})

    def emit(self, kind, scene, line, **kw):
        step = dict(kind=kind, **kw, source=dict(file=scene+'.ss', line=line))
        self.steps.append(step)
        return step

    def scene(self, scene, line, effect, portraits=(), resource=None, close=None):
        self.emit('scene', scene, line, resource=resource or self.background,
                  portraits=list(portraits), effect_id=effect, **self.effects[effect],
                  interruptible=True, close_window=self.close if close is None else close)
        self.close = False

    def compile(self, scene, first=1, last=100000):
        ts = tokens(scene, first, last)
        end = self.block(ts, 0, scene, False)
        assert end == len(ts), (scene, ts[end:])

    def block(self, ts, i, scene, nested):
        while i < len(ts):
            line, text = ts[i]
            if text == '}':
                assert nested
                return i+1
            if text.startswith('IF('):
                exits = []
                while True:
                    line, head = ts[i]
                    branch = None
                    if head != 'ELSE':
                        m = re.fullmatch(r'(?:ELSE)?IF\((.+?)(==|!=|>=|<=|>|<)(.+)\)', head)
                        if not m: raise ValueError(head)
                        branch = self.emit('branch', scene, line, left=value(m[1]), op=m[2],
                                           right=value(m[3]), false_target=0)
                    assert ts[i+1][1] == '{', ts[i:i+2]
                    i = self.block(ts, i+2, scene, True)
                    exits.append(self.emit('goto', scene, line, target=0))
                    if branch: branch['false_target'] = len(self.steps)
                    if i >= len(ts) or not ts[i][1].startswith('ELSE'): break
                for jump in exits: jump['target'] = len(self.steps)
                continue
            if 'SELMSG(' in text:
                variable = text.split('=', 1)[0]
                opts = []
                while True:
                    i += 1
                    n, t = ts[i]
                    if t == ')': break
                    m = re.search(r'@mes_sel\(\s*(\d+)', t)
                    assert m, (scene,n,t)
                    ident = int(m[1]); opts.append(dict(text=self.translations[ident], text_id=ident))
                self.emit('choice', scene, line, variable=variable, options=opts)
            else:
                self.statement(scene, line, text)
            i += 1
        if nested: raise ValueError('Unclosed source block')
        return i

    def statement(self, scene, line, text):
        before = len(self.steps)
        if text.startswith('#'):
            if not re.fullmatch(r'#(?:IN|OUT|Z\d+)', text): self.labels[(scene,text)] = len(self.steps)
        elif m := re.search(r'@mes\(\s*(\d+)\s*,', text):
            ident = int(m[1]); row = self.rows[scene][ident]
            nodeid = (f'chapter1.{ident:05d}' if scene=='seen0414' else
                      f'chapter2.{ident:05d}' if scene=='seen0415' else f'chapter2.ryou.{ident:08d}')
            speaker = row['speaker_original'].strip('【】')
            speaker = {'女の子':'女孩','女生徒':'女学生','生徒':'学生','教師':'教师','声':'声音'}.get(speaker,speaker)
            self.nodes.append(dict(id=nodeid, text=row['chinese'], speaker=speaker, scene='chapter',
                                   voice=self.pending_voice, source=dict(scene=scene,line=line,text_id=ident),
                                   text_size=30.75 if '@SIZE(36)' in text else 27))
            self.pending_voice = None
            if '@SHAKE(' in text:
                pat = int(re.search(r'@SHAKE\((\d+)\)',text)[1]);self.emit('shake',scene,line,pattern=pat)
            self.emit('message', scene,line,node_id=nodeid,text_id=ident,scene_file=scene)
        elif m := re.fullmatch(r'@HAIKEI\s*=\s*\((\w+)\)',text,re.I):
            self.background,self.close=m[1].upper(),True
        elif m := re.fullmatch(r'@(BC00|FG00)\(\s*(\d+)(.*)\)',text,re.I):
            args=m[3].strip().lstrip(',').strip()
            portraits = re.findall(r'(?:CG\w+|FGMS\d+)',args,re.I)
            if args and not portraits: raise ValueError(text)
            self.scene(scene,line,int(m[2]),[p.upper() for p in portraits])
        elif m := re.fullmatch(r'@FADE\((\d+)\)',text):
            self.background='KURO';self.scene(scene,line,int(m[1]),close=True)
        elif text=='@KEIKA00':
            bg=self.background
            self.scene(scene,line,3,resource='KURO',close=True)
            self.scene(scene,line,3,resource=bg)
        elif m := re.fullmatch(r'@MPLAY\(([^,)]+)(?:,\s*(\d+))?\)',text):
            name=m[1].strip();self.emit('music',scene,line,resource=self.music.get(name,name),fade_ms=int(m[2] or 0))
        elif m := re.fullmatch(r'@MFADE\((\d+)\)',text):
            self.emit('music_fade',scene,line,duration_ms=int(m[1]))
        elif m := re.fullmatch(r'@KOE\((\d+),\s*(\d+)\)',text):
            ident=f'{int(m[1]):09d}';self.pending_voice=ident
            self.emit('voice',scene,line,clip_id=ident,voice_id=ident,actor_code=int(m[2]))
        elif m := re.fullmatch(r'TIMEWAIT(_KEY)?\((\d+)\)',text):
            self.emit('wait',scene,line,duration_ms=int(m[2]),interruptible=bool(m[1]))
        elif m := re.fullmatch(r'FARCALL\((seen\d+)(?:,\s*(\d+))?\)',text):
            assert m[1]=='seen3415';self.emit('call',scene,line,scene_file=m[1]);self.compile(m[1])
        elif m := re.fullmatch(r'JUMP\((seen\d+)\)',text):
            assert m[1]=='seen0415';self.emit('chapter',scene,line,date='4月15日 · 第二章')
            self.compile(m[1],last=175)
        elif text=='RETURN':self.emit('return',scene,line)
        elif text=='CLOSE':self.emit('window',scene,line,show=False)
        elif m := re.fullmatch(r'GOTO\s+(#\w+)',text):
            self.fixups.append((self.emit('goto',scene,line,target=0),(scene,m[1])))
        elif m := re.fullmatch(r'@FULLQUAKE_PAT\((\d+),(\d+),(\d+)\)',text):
            self.emit('shake',scene,line,pattern=int(m[1]),source_parameters=list(map(int,m.groups())))
            self.emit('wait',scene,line,duration_ms=400,interruptible=False)
        elif text=='@FULLQUAKE_STOP': self.emit('shake',scene,line,pattern=0)
        elif m := re.fullmatch(r'(@[^=]+)=(@[^=]+|\d+)',text):
            raw=m[2].strip()
            self.emit('assign',scene,line,variable=m[1],value=value(str(self.constants.get(raw,raw))))
        elif m := re.fullmatch(r'@日付データ\((SDTA\d+)\)',text):
            self.calendar_date=m[1]
            self.emit('unsupported',scene,line,classification='nonvisual_metadata',command=text,
                      reason='Date resource name is resolved by the following calendar call.')
        elif text=='@カレンダー':
            ident=self.calendar_date[-4:]
            assert ident in ['0414','0415'],ident
            self.emit('calendar_start',scene,line,id=ident,illustration='SCLAP00' if ident=='0414' else 'SCLAP01',
                      label='4月14日（周一）' if ident=='0414' else '4月15日（周二）',
                      background='SCLAB00',date_resource='SCLA'+ident+'_ZH',creates_savepoint=True,
                      macro_source=dict(file='_CL_forCLANNAD.ss',line=600))
            for kind,fields,source_line in [
                ('wait',dict(duration_ms=1000,interruptible=True),689),
                ('calendar_phase',dict(phase='background'),692),
                ('wait',dict(duration_ms=1000,interruptible=True),696),
                ('calendar_phase',dict(phase='parts'),698),
                ('wait',dict(duration_ms=800,interruptible=True),712),
                ('wait',dict(duration_ms=2000,interruptible=True),715)]:
                self.emit(kind,scene,line,**fields,macro_source=dict(file='_CL_forCLANNAD.ss',line=source_line))
        elif text.startswith('@SET_TITLE('):
            self.emit('unsupported',scene,line,classification='nonvisual_metadata',command=text,
                      reason='Localized operating-system window title metadata retained.')
        else:raise ValueError(f'Unresolved active source: {scene}:{line} {text}')
        self.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=len(self.steps)-before))

    def result(self):
        # Prefix ends exactly at @mes(680); preserve its existing voices and IDs.
        self.compile('seen0414',first=222)
        for step,label in self.fixups:step['target']=self.labels[label]
        self.score.update(version=2,scope='Complete seen0414 including seen6900; seen0415 through line 175 including complete seen3415.',
                          transitions={str(k):v for k,v in self.effects.items() if k in [0,2,3,4,20]})
        # Explore all source branches with each original persistent rap-count value.
        routes, edges, states, choices_at, choice_targets = {}, {}, {}, {}, {}
        for rap in range(8):
            for selection in itertools.product(range(2),repeat=3):
                flags={'@ラップ回数':rap};pc=0;previous=None;selected=[];bg='KURO';portraits=[];music='BGM26A';pending_choice=None
                for _ in range(len(self.steps)*2):
                    if pc>=len(self.steps):break
                    step=self.steps[pc];pc+=1;k=step['kind']
                    if k=='branch':
                        if not condition(step,flags):pc=step['false_target']
                    elif k=='goto':pc=step['target']
                    elif k=='assign':flags[step['variable']]=evaluate(step['value'],flags)
                    elif k=='scene':bg=step['resource'];portraits=step.get('portraits',[])
                    elif k=='music':music=step['resource']
                    elif k=='choice':
                        chosen=selection[len(selected)];selected.append(chosen);flags[step['variable']]=chosen
                        choices_at.setdefault(previous,step['options'])
                        pending_choice=(previous,chosen)
                    elif k=='message':
                        id=step['node_id']
                        routes.setdefault(id,dict(initial_flags={'@ラップ回数':rap},choices=selected.copy()))
                        states.setdefault(id,dict(background=bg,portraits=portraits.copy(),music=music))
                        if pending_choice:
                            choice_targets.setdefault(pending_choice,set()).add(id);pending_choice=None
                        if previous:edges.setdefault(previous,set()).add(id)
                        previous=id
                else:raise AssertionError('Unexpected source loop')
        assert set(routes)=={n['id'] for n in self.nodes},set(n['id'] for n in self.nodes)-set(routes)
        for node in self.nodes:
            state=states[node['id']];node.update(background=state['background'],portraits=state['portraits'])
            node['music_resource']=state['music']
            node['alternatives']=sorted(edges.get(node['id'],()))
            node['next']=node['alternatives'][0] if node['alternatives'] else None
            if node['id'] in choices_at:
                node['choices']=[dict(text=o['text'],target=sorted(choice_targets[(node['id'],i)])[0])
                                 for i,o in enumerate(choices_at[node['id']])]
                node['next']=None
        self.story.update(id='clannad-april14-and-april15-two-scenes-v5',title='四月十四日 / 四月十五日',
                          scope=self.score['scope'],nodes=self.nodes)
        routes['chapter1.02520']=dict(initial_flags={'@ラップ回数':1},choices=[0])
        self.score['review_routes']=routes
        new_groups={}
        for i,s in enumerate(self.steps):new_groups.setdefault((s['source']['file'],s['source']['line']),[]).append(i)
        legacy=json.loads((BASE/'assets/direction/legacy-v5-fingerprints.json').read_text())
        self.score['compatible_revisions']=[]
        for revision in legacy:
            old=json.loads((BASE/'assets/direction'/revision['baseline']).read_text())
            assert len(old['steps']) == revision['event_count']
            old_groups={}
            for i,s in enumerate(old['steps']):old_groups.setdefault((s['source']['file'],s['source']['line']),[]).append(i)
            cursors=[0]*(len(old['steps'])+1)
            for key,indices in old_groups.items():
                new_indices=new_groups[key]
                assert len(indices)==len(new_indices) or (len(indices)==1 and key[1] in [16,241]),key
                for ordinal,index in enumerate(indices):
                    cursors[index+1]=new_indices[ordinal if len(indices)==len(new_indices) else -1]+1
            self.score['compatible_revisions'].append(dict(fingerprint=revision['fingerprint'],cursors=cursors))
        self.score['coverage']=dict(message_count=len(self.nodes),event_count=len(self.steps),
                                   by_kind=dict(Counter(s['kind'] for s in self.steps)),
                                   explored_fixtures=64,all_messages_reachable=True,unresolved_visual=[],
                                   active_source_lines=self.coverage)
        self.score['sources'] += [dict(file=s+'.ss',sha256=sha(SOURCE/(s+'.ss'))) for s in ['seen0415','seen3415']]
        self.score['limitations']=['Bounded compiler for this authored scope, not a general Siglus VM.',
                                  'Native wipe 101 is a deterministic dissolve adaptation; timing and source ID retained.',
                                  'Quake 013 uses source wait/period/amplitudes with a deterministic native offset.']
        return self.story,self.score


def main():
    story,score=Compiler().result()
    for path,data in [('assets/story/opening.json',story),('assets/direction/opening.json',score)]:
        (BASE/path).write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')
    entries=[]
    entries.append(dict(group=0,label='4月14日 · 日期标题',detail='完整日期过场，然后进入课堂',node_id='chapter1.00700',calendar='0414'))
    shots=[('白色世界','prologue.1000160'),('上学的路','hill.00040'),('空荡的校门','hill.00160'),
           ('仰望天空','hill.sigh'),('树下的女孩','hill.girl'),('轻轻点头','hill.nod'),
           ('你喜欢这所学校吗','hill.question'),('惊讶的回眸','hill.surprised'),
           ('风起时的渚','hill.breeze'),('樱花坂道','hill.uphill')]
    shots += [('课堂点名','chapter1.00700'),('放学','chapter1.00810'),('傍晚校门','chapter1.00860'),
              ('归途与回忆','chapter1.00920'),('父亲与家庭','chapter1.00990'),
              ('住宅巷道','chapter1.01040'),('回到家中','chapter1.01080'),('夜晚的小镇','chapter1.01100'),
              ('学生宿舍','chapter1.01130'),('走廊的骚动','chapter1.01230'),
              ('春原的房间','chapter1.01490'),('夜深的谈话','chapter1.02210'),
              ('录音带的选择','chapter1.02390')]
    for label,id in shots:entries.append(dict(group=0,label=label,detail='第一章 · 4月14日',node_id=id))
    entries.append(dict(group=1,label='4月15日 · 日期标题',detail='完整日期过场，然后进入坂道',node_id='chapter2.03030',calendar='0415'))
    for label,id in [('坂道再会','chapter2.03030'),('早晨的教室','chapter2.03610'),
                     ('课间与藤林椋','chapter2.ryou.02002020')]:
        entries.append(dict(group=1,label=label,detail='第二章 · 第1场 坂道 / 第2场 教室',node_id=id))
    branches=[('录音：初次尝试','chapter1.02440'),('录音：不录了','chapter1.02970'),
              ('录音：多周目选项','chapter1.02520')]
    for i,id in enumerate([2610,2650,2700,2740,2770,2810,2860],1):
        branches.append((f'即兴录音 · 第{i}种',f'chapter1.{id:05d}'))
    branches += [('椋：选择之前','chapter2.ryou.02002430'),
                 ('椋：道歉','chapter2.ryou.02002480'),('椋：不当回事','chapter2.ryou.02003180')]
    for label,id in branches:entries.append(dict(group=2,label=label,detail='按原版条件重建的检查路径',node_id=id))
    ids={n['id'] for n in story['nodes']}
    assert all(e['node_id'] in ids for e in entries),[e for e in entries if e['node_id'] not in ids]
    (BASE/'assets/story/checkpoints.json').write_text(json.dumps(entries,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(score['coverage'] | {'active_source_lines':'retained in score'},ensure_ascii=False,indent=2))


if __name__=='__main__':main()
