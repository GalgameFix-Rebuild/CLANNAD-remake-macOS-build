"""Export the completed April 14–May 12 scope, including called events.

This is a bounded source compiler, not an arbitrary Siglus VM. Every executed
statement is classified, and every authored branch is explored before export.
The reviewed opening prefix is retained byte-for-byte as a regression fixture.
"""
from __future__ import annotations
import copy
import csv
import hashlib
import itertools
import json
import re
from collections import Counter
from pathlib import Path
from parse_opening_direction import BASE, SOURCE, CONFIG, cleaned_lines, sha
from chapter_dates import ordinal, month_day, date_id, label as date_label, parse_id

PREFIX_STORY = BASE/'assets/story/prologue.json'
PREFIX_SCORE = BASE/'assets/direction/prologue.json'
SCENES = ['seen0414', 'seen0415', 'seen3415', 'seen4415', 'seen2415',
          'seen0416', 'seen0417', 'seen0418', 'seen6900',
          'seen2416', 'seen3416', 'seen6416',
          'seen1417', 'seen2417', 'seen3417', 'seen4417', 'seen6417',
          'seen1418', 'seen2418', 'seen3418', 'seen4418', 'seen5418', 'seen6418', 'seen0001',
          'seen0419', 'seen0420', 'seen0421', 'seen2419', 'seen3419', 'seen4419',
          'seen5419', 'seen6419', 'seen4420', 'seen6420', 'seen1421', 'seen2421',
          'seen3421', 'seen4421', 'seen5421', 'seen6421', 'seen0555', 'seen1001',
          'seen7100', 'seen7500', 'seen7600', 'seen0422', 'seen1422', 'seen2422',
          'seen3422', 'seen4422', 'seen5422', 'seen6422', 'seen1002',
          'seen0423', 'seen1423', 'seen2423', 'seen3423', 'seen4423', 'seen5423', 'seen6423',
          'seen0424', 'seen2424', 'seen3424', 'seen4424', 'seen5424', 'seen6424',
          'seen0425', 'seen2425', 'seen3425', 'seen4425', 'seen5425', 'seen6425',
          'seen1003', 'seen1004', 'seen1005', 'seen0666', 'seen7400', 'seen0444',
          'seen0426', 'seen1426', 'seen2426', 'seen3426', 'seen4426', 'seen5426', 'seen6426',
          'seen6726', 'seen6444', 'seen1006',
          'seen1427', 'seen4427', 'seen6427', 'seen6727']

# Shared route files also contain later days. Compile only source-bounded
# entrypoints used by April 14–27; never run into a future route by fallthrough.
SOURCE_RANGES = {'seen6900': [(79, 735)], 'seen7100': [(1, 1595)],
                 'seen7500': [(1, 4385)], 'seen7600': [(1, 1787), (1788, 2146)], 'seen7400': [(1, 3934), (3935, 5487), (5488, 8116)],
                 'seen6444': [(1, 528)]}
MAIN_DAYS = {f'seen04{day}': day for day in range(14, 27)}
DAY_NAMES = ['一', '二', '三', '四', '五', '六', '七', '八', '九', '十', '十一', '十二', '十三', '十四', '十五']


def message_id(scene, ident):
    if scene == 'seen0001': return f'performance.{ident:08d}'
    if scene == 'seen6900': return f'fantasy.{ident:08d}'
    special = {'seen0555': 'gamebook', 'seen1001': 'fuko-prank', 'seen1002': 'fuko-prank2',
               'seen1003': 'fuko-prank3', 'seen1004': 'fuko-prank4', 'seen1005': 'fuko-prank5', 'seen1006': 'fuko-prank6',
               'seen0666': 'sunohara-ending', 'seen7400': 'mei', 'seen0444': 'school-ending', 'seen6444': 'nagisa-departure', 'seen6726': 'nagisa-mei',
               'seen6727': 'nagisa-mei27', 'seen6728': 'nagisa-mei28', 'seen1008': 'fuko-prank7',
               'seen6445': 'nagisa-may-departure',
               'seen4904': 'kotomi-bad-date', 'seen4999': 'kotomi-bad-epilogue',
               'seen6729': 'nagisa-mei29', 'seen1009': 'fuko-prank8',
               'seen7300': 'yukimura-ending', 'seen6800': 'after-story', 'seen6801': 'after-story', 'seen6802': 'after-story', 'seen6803': 'after-story', 'seen3001': 'kyou-after', 'seen7200': 'akio-after', 'seen7000': 'sanae', 'seen7100': 'yoshino', 'seen7500': 'misae', 'seen7600': 'kappei', 'seen4800': 'kotomi-epilogue'}
    if scene in special: return f'{special[scene]}.{ident:08d}'
    chapter = parse_id('0' + scene[-3:]) - 13
    if scene[4] == '0': return f'chapter{chapter}.{ident:05d}'
    role = {'1':'fuko','2':'tomoyo','3':'ryou','4':'kotomi','5':'yukine','6':'nagisa'}[scene[4]]
    return f'chapter{chapter}.{role}.{ident:08d}'


def tokens(scene, first=1, last=100000):
    result = []
    # This route omits calendar macros, but its authored date headings are
    # explicit. Retain them without inventing a calendar animation.
    route_dates={}
    if scene=='seen7500':
        for line,text in enumerate((SOURCE/(scene+'.ss')).read_text().splitlines(),1):
            heading=text.translate(str.maketrans('０１２３４５６７８９','0123456789'))
            m=re.search(r';.*■\s*4月(\d+)日',heading)
            if m and 22<=int(m[1])<=25 and first<=line<=last:
                route_dates[line]=int(m[1])
    for line, text in cleaned_lines(scene+'.ss'):
        if line in route_dates:result.append((line,f'@SOURCE_DATE({route_dates[line]})'))
        if not first <= line <= last or not text or text.startswith(';'): continue
        text = text.replace('＠', '@')
        text = re.sub(r'@fade\(', '@FADE(', text, flags=re.I)
        text = text.replace('@@IF(呼称＿渚→朋也)', 'IF(@呼称＿渚→朋也＿朋也くん==0)')
        text = text.replace('@@IF(呼称＿早苗→朋也)', 'IF(@呼称＿早苗→朋也＿朋也さん==0)')
        if '@mes' not in text:text=text.split(';',1)[0]
        for token in re.findall(r'[{}]|[^{}]+', text):
            token = token.strip()
            token = re.sub(r'^(if|elseif|else|goto|return)\b', lambda m:m[0].upper(), token, flags=re.I)
            if token: result.append((line, token))
    if scene=='seen1514':
        # par0 chooses either Nagisa or Furukawa; par1 is shared. Complete
        # each mutually exclusive group inside its own branch, preserving the
        # original locations rather than statically accumulating both names.
        ending=next((row for row in result if row[0]==580 and '@par_end' in row[1]),None)
        if ending:
            rebuilt=[]
            for row in result:
                if row==ending:continue
                if row[0] in (576,579) and row[1]=='}':rebuilt.append(ending)
                rebuilt.append(row)
            assert rebuilt.count(ending)==2
            result=rebuilt
    if scene=='seen1518':
        # Tomoya/Sunohara are shared; the third speaker is either Nagisa or Furukawa.
        prefix=[row for row in result if row[0] in (1001,1002) and '@mes_par' in row[1]]
        if prefix:
            assert len(prefix)==2
            rebuilt=[]
            for row in result:
                if row in prefix:continue
                if row[0] in (1004,1007) and '@mes_par2' in row[1]:rebuilt.extend(prefix)
                rebuilt.append(row)
            result=rebuilt
    return result


def value(raw):
    raw = raw.strip()
    if '+' in raw:
        return {'sum':[value(part) for part in raw.split('+')]}
    if m := re.fullmatch(r'(@.+?)\s*([+-])\s*(\d+)', raw):
        return {'variable': m[1], 'offset': int(m[3]) * (1 if m[2] == '+' else -1)}
    return {'variable': raw} if raw.startswith('@') else {'literal': int(raw, 10)}


def evaluate(v, flags):
    if 'sum' in v:return sum(evaluate(part,flags) for part in v['sum'])
    return (flags.get(v['variable'], 0) if 'variable' in v else v['literal']) + v.get('offset', 0)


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
        self.last_voice_id=None
        self.calendar_date = 'SDTA0414'
        self.labels, self.fixups = {}, []
        self.calls, self.functions, self.ends = [], {}, []
        self.character_tone = 0
        self.message_nowait = False
        self.parallel = []
        self.filter_mode, self.pending_filter = 'none', None
        self.coverage = copy.deepcopy(self.score['coverage']['active_source_lines'])
        self.rows = {s: {r['text_id']: r for r in json.loads(
            (BASE/f'reference/original/scripts/dialogue-zh/{s}.json').read_text())['dialogue']}
            for s in SCENES}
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

    def v(self, raw):
        if '+' in raw:return {'sum':[self.v(part) for part in raw.split('+')]}
        return value(str(self.constants.get(raw.strip(), raw.strip())))

    def test(self, expression, scene, line):
        """Lower compound conditions to short-circuit branches, preserving integers."""
        expression=expression.strip()
        while expression.startswith('('):
            depth=0
            for i,c in enumerate(expression):
                depth += (c=='(')-(c==')')
                if depth==0:break
            if i!=len(expression)-1:break
            expression=expression[1:-1].strip()
        for op in ['||','&&']:
            depth=0
            for i,c in enumerate(expression):
                depth+=(c=='(')-(c==')')
                if depth==0 and expression[i:i+2]==op:
                    yes,no=self.test(expression[:i],scene,line)
                    for step,key in (no if op=='||' else yes):step[key]=len(self.steps)
                    yes2,no2=self.test(expression[i+2:],scene,line)
                    return (yes+yes2,no2) if op=='||' else (yes2,no+no2)
        m=re.fullmatch(r'(.+?)(==|!=|>=|<=|>|<)(.+)',expression)
        if not m:raise ValueError(expression)
        branch=self.emit('branch',scene,line,left=self.v(m[1]),op=m[2],right=self.v(m[3]),false_target=0)
        yes=self.emit('goto',scene,line,target=0)
        return [(yes,'target')],[(branch,'false_target')]

    def scene(self, scene, line, effect, portraits=(), resource=None, close=None, inherit_filter=False,update_background=False):
        self.emit('scene', scene, line, resource=resource or self.background,
                  portraits=list(portraits), effect_id=effect, **self.effects[effect],
                  interruptible=True, close_window=self.close if close is None else close,
                  **({'inherit_filter':True} if inherit_filter else {}),
                  **({'update_background':True} if update_background else {}),
                  **({'filter_mode': self.filter_mode} if self.filter_mode!='none' else {}))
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
                    false_exits = []
                    if head != 'ELSE':
                        m = re.fullmatch(r'(?:ELSE)?IF\((.*)\)', head)
                        if not m: raise ValueError(head)
                        if not m[1].startswith('(') and not any(op in m[1] for op in ['&&','||']):
                            c=re.fullmatch(r'(.+?)(==|!=|>=|<=|>|<)(.+)',m[1])
                            branch=self.emit('branch',scene,line,left=self.v(c[1]),op=c[2],right=self.v(c[3]),false_target=0)
                            false_exits=[(branch,'false_target')]
                        else:
                            true_exits,false_exits=self.test(m[1],scene,line)
                            for step,key in true_exits:step[key]=len(self.steps)
                    assert ts[i+1][1] == '{', ts[i:i+2]
                    i = self.block(ts, i+2, scene, True)
                    exits.append(self.emit('goto', scene, line, target=0))
                    for step,key in false_exits:step[key]=len(self.steps)
                    if i >= len(ts) or not ts[i][1].startswith('ELSE'): break
                for jump in exits: jump['target'] = len(self.steps)
                continue
            if 'SELMSG(' in text or 'SELBTN(' in text:
                variable = text.split('=', 1)[0]
                skill_menu = 'SELBTN(' in text
                opts = []
                while True:
                    i += 1
                    n, t = ts[i]
                    if t == ')': break
                    if skill_menu and not t.startswith(('@mes_sel(', '@mes_str(')):
                        skills = {'@風子スキル選択文字列『鼻からジュースを飲ませる』': (17001020, '@鼻からジュースを飲ませたＬＶ'),
                                  '@風子スキル選択文字列『どこかに置いてくる』': (17001030, '@どこかに置いてきたＬＶ'),
                                  '@風子スキル選択文字列『話している相手をすり替える』': (17001040, '@話している相手をすり替えたＬＶ'),
                                  '@風子スキル選択文字列『抱いている彫刻をすり替える』': (17001050, '@抱いている彫刻をすり替えたＬＶ')}
                        ident, level = skills[t.rstrip(',')]
                        opts.append(dict(text=self.translations[ident], text_id=ident, level_variable=level))
                        continue
                    m = re.search(r'@mes_(?:sel|str)\(\s*(\d+)', t)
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
        if m:=re.fullmatch(r'@SOURCE_BOUNDARY\(([^)]+)\)',text):
            self.ends.append(self.emit('goto',scene,line,target=0,next_scene=m[1]))
            return
        if m:=re.fullmatch(r'@SOURCE_DATE\((\d+)\)',text):
            day=int(m[1])
            self.emit('chapter',scene,line,date=f'4月{day}日 · 第{DAY_NAMES[day-14]}章')
            for variable,n in [('@日付月',4),('@日付日',day),('@日付曜日',(day-14)%7+1)]:
                self.emit('assign',scene,line,variable=variable,value=dict(literal=n))
            return
        if re.fullmatch(r'(?:@BC00\([^)]*\))?(?:\s*@ゾリオン(?:水平|左上|右上|交差))+',text) and text.count('@')>1:
            for part in re.findall(r'@BC00\([^)]*\)|@ゾリオン(?:水平|左上|右上|交差)',text):self.statement(scene,line,part)
            return
        # These authored prefixes execute before the message/CLEAR on the
        # same source line. Do not let the text parser swallow their audio.
        if m:=re.fullmatch(r'(@(?:PCMPLAY|MFADE|MPLAY)\([^)]*\))(.+)',text,re.I):
            self.statement(scene,line,m[1]);self.statement(scene,line,m[2].strip())
            return
        from chapter_commands import command
        if command(self,scene,line,text):
            self.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=len(self.steps)-before))
            return
        if text.startswith('#'):
            if text not in ['#IN','#OUT']: self.labels[(scene,text)] = len(self.steps)
            if scene=='seen6426' and text=='#Z00':
                self.emit('chapter',scene,line,date='4月26日 · 第十三章')
        elif m := re.search(r'@mes(?:_par[0-3])?\(\s*(\d+)\s*,', text):
            ident = int(m[1]); row = self.rows[scene].get(ident)
            if row is None:
                raw=re.search(r'@mes(?:_par[0-3])?\(\s*\d+\s*,([^,]*),',text)
                row=dict(speaker_original=raw[1].strip(),chinese=self.translations[ident])
            nodeid = message_id(scene, ident)
            speaker = row['speaker_original'].strip('【】')
            speaker = {'女の子':'女孩','女生徒':'女学生','生徒':'学生','教師':'教师','声':'声音',
                       'ことみ':'琴美','親方':'老板','作業員':'施工员','ジョニー':'乔尼','店長':'店长','助産婦':'助产士','医師':'医师',
                       'ガキども':'小孩','主婦':'主妇','親父':'父亲'}.get(speaker,speaker)
            node=dict(id=nodeid, text=row['chinese'], speaker=speaker, scene='chapter',
                                   voice=self.pending_voice, source=dict(scene=scene,line=line,text_id=ident),
                                   text_size=min(34.125, (int(re.search(r'@SIZE\((\d+)\)',text)[1])+5)*.75) if '@SIZE(' in text else 27)
            if '@mes_par' in text:
                self.parallel.append(node)
                if '@par_end' not in text:
                    self.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=0,classification='parallel_message_part'))
                    return
                parts=self.parallel;self.parallel=[]
                # The second May18 variant shares its first two original serials.
                # Give it the alternative third serial as primary ID; retain every part's source identity.
                alternate=scene=='seen1518' and parts[-1]['source']['text_id']==4110580
                if scene=='seen1518' and parts[-1]['source']['text_id'] in (4110560,4110580):
                    for part in parts:part['voice']=self.last_voice_id
                node=copy.deepcopy(parts[-1] if alternate else parts[0]);node['parallel']=parts
                node['speaker']=' / '.join(p['speaker'] for p in parts)
                node['text']='　　'.join(p['text'] for p in parts)
                nodeid=node['id'];ident=node['source']['text_id']
            known = getattr(self, 'known_message_nodes', {})
            if getattr(self, 'reuse_message_ids', False) and nodeid in known:
                previous = known[nodeid]
                for field in ['text', 'speaker', 'source', 'text_size']:
                    assert previous.get(field) == node.get(field), (nodeid, field)
            else:
                self.nodes.append(node)
                known[nodeid] = node
            self.pending_voice = None
            if getattr(self, 'inline_message_tails', False) and '@GCLS(0,255,255,255)' in text:
                # The text macro queues dialogue; the inline clear runs before
                # its RET barrier. GCLS fills immediately without a wipe.
                self.scene(scene,line,0,resource='SIRO',close=False)
                self.steps[-1]['duration_ms']=0
            if '@SHAKE(' in text:
                pat = int(re.search(r'@SHAKE\((\d+)\)',text)[1]);self.emit('shake',scene,line,pattern=pat)
            if m := re.search(r'@BUP_TIME\((\w+),(\d+)\)',text):
                self.emit('portrait_schedule',scene,line,resource=m[1].upper(),delay_ms=int(m[2])-300,
                          duration_ms=300,macro_source=dict(file='_system_adv.inc',line=666))
            if 'FARCALL(seen0001)' in text:
                self.emit('portrait_motion',scene,line,motion='rotate',duration_ms=500,
                          macro_source=dict(file='seen0001.ss',line=20))
            inline_book = re.findall(r'@(?:PCMPLAY|TIMEWAIT)\([^)]*\)',text) if scene=='seen0555' or getattr(self,'inline_message_tails',False) else []
            self.emit('message', scene,line,node_id=nodeid,text_id=ident,scene_file=scene,
                      **({'wait_for_input':False} if inline_book or self.message_nowait or getattr(self,'source_auto_mode',False) or ((scene=='seen0001' or getattr(self,'inline_message_tails',False)) and '@RET' not in text) else {}))
            if '@par_end' in text and not getattr(self,'source_auto_mode',False):self.steps[-1].pop('wait_for_input',None) # Original multi_msg ends in @RET.
            # Authored sounds/waits can follow the text macro. Keep
            # their authored order, rather than silently dropping the tail.
            for inline in inline_book:self.statement(scene,line,inline)
            if inline_book and '@RET' in text:self.emit('message_gate',scene,line)
        elif m := re.fullmatch(r'@HAIKEI\s*=\s*\(\$filename_translate\((FGCD0[1-6])\)\)',text,re.I):
            self.background,self.close=m[1].upper()+'_ZH',True
            self.filter_mode,self.pending_filter=self.pending_filter or 'none',None
            self.emit('prepare_scene',scene,line,resource=self.background,filter_mode=self.filter_mode,
                      macro_source=dict(file='_CL_forCLANNAD.ss',line=1016))
        elif m := re.fullmatch(r'@HAIKEI\s*=\s*\((\w+)\)',text,re.I):
            self.background,self.close=m[1].upper(),True
            self.filter_mode,self.pending_filter=self.pending_filter or 'none',None
            self.emit('prepare_scene',scene,line,resource=self.background,filter_mode=self.filter_mode)
        elif m := re.fullmatch(r'@(BC00|FG00)\(\s*(\d+)(.*)\)',text,re.I):
            args=m[3].strip().lstrip(',').strip()
            portraits = re.findall(r'(?:CG\w+|FG\w+)',args,re.I)
            if args and not portraits: raise ValueError(text)
            # Original back-effect settings belong to the next authored wipe.
            # Consume portrait filters here so they cannot tint a later HAIKEI.
            pending=getattr(self,'inline_message_tails',False) and self.pending_filter is not None
            if pending:self.filter_mode,self.pending_filter=self.pending_filter,None
            self.scene(scene,line,int(m[2]),[p.upper() for p in portraits],resource='CURRENT',close=False,inherit_filter=not pending)
        elif m := re.fullmatch(r'@FADE\((\d+)\)',text):
            self.background='KURO';self.scene(scene,line,int(m[1]),close=True,update_background=True)
        elif text in ['@KEIKA00','@KEIKA01','@KEIKA03']:
            bg=self.background
            effect={'@KEIKA00':3,'@KEIKA01':2,'@KEIKA03':7}[text]
            self.scene(scene,line,effect,resource='KURO',close=True)
            self.scene(scene,line,effect,resource='CURRENT',inherit_filter=True)
        elif m := re.fullmatch(r'@MPLAY\(([^,)]+)(?:,\s*(\d+))?\)',text):
            name=m[1].strip();self.emit('music',scene,line,resource=self.music.get(name,name),fade_ms=int(m[2] or 0))
        elif m := re.fullmatch(r'@MFADE\((\d+)\)',text):
            self.emit('music_fade',scene,line,duration_ms=int(m[1]))
        elif m := re.fullmatch(r'@KOE\((\d+),\s*(\d+)\)',text):
            ident=f'{int(m[1]):09d}';self.pending_voice=ident
            self.last_voice_id=ident
            self.emit('voice',scene,line,clip_id=ident,voice_id=ident,actor_code=int(m[2]))
        elif m := re.fullmatch(r'@?TIMEWAIT(_KEY)?\((\d+)\)',text):
            self.emit('wait',scene,line,duration_ms=int(m[2]),interruptible=bool(m[1]))
        elif m := re.fullmatch(r'FARCALL\((seen\d+)(?:,\s*(\d+))?\)',text):
            assert m[1] in SCENES
            entry=int(m[2] or 0)
            call=self.emit('call',scene,line,scene_file=m[1],**({'entry':entry} if entry else {}))
            if m[1]=='seen3415':self.compile(m[1])  # Keep the released prefix's cursors stable.
            else:self.calls.append((call,m[1],entry))
        elif m := re.fullmatch(r'JUMP\((seen\d+)(?:,\s*(\d+))?\)',text):
            if m[1] in MAIN_DAYS:
                day=MAIN_DAYS[m[1]];chapter=DAY_NAMES[day-14]
                self.emit('chapter',scene,line,date=f'4月{day}日 · 第{chapter}章');self.compile(m[1])
            elif m[1] in SCENES:
                self.fixups.append((self.emit('goto',scene,line,target=0),(m[1],f'#Z{int(m[2] or 0):02d}')))
            elif m[1] in getattr(self,'bounded_next_scenes',()) or re.fullmatch(r'seen(?:[0-6]4(?:27|28|29|30)|672[789]|[1-6]50[1-8])',m[1]) or m[1] == 'seen6445':
                self.ends.append(self.emit('goto',scene,line,target=0,next_scene=m[1]))
            else:raise ValueError(text)
        elif text=='RETURN':self.emit('return',scene,line)
        elif text.upper()=='CLOSE':self.emit('window',scene,line,show=False)
        elif m := re.fullmatch(r'GOTO\s+(#\w+)',text):
            self.fixups.append((self.emit('goto',scene,line,target=0),(scene,m[1])))
        elif m := re.fullmatch(r'@FULLQUAKE_PAT\((\d+),(\d+),(\d+)\)',text):
            self.emit('shake',scene,line,pattern=int(m[1]),source_parameters=list(map(int,m.groups())))
            self.emit('wait',scene,line,duration_ms=400,interruptible=False)
        elif text=='@FULLQUAKE_STOP': self.emit('shake',scene,line,pattern=0)
        elif m := re.fullmatch(r'(@[^=+]+)\+=\s*(\d+)\s*',text.split(';;')[0].strip()):
            self.emit('assign',scene,line,variable=m[1],value=dict(variable=m[1],offset=int(m[2])))
        elif m := re.fullmatch(r'(@[^=]+)=(@[^=]+|\d+)',text):
            raw=m[2].strip()
            self.emit('assign',scene,line,variable=m[1],value=value(str(self.constants.get(raw,raw))))
            if m[1]=='@日付曜日':self.calendar_weekday=int(self.constants.get(raw,raw))
        elif m := re.fullmatch(r'@日付データ\((SDT[AB]\d+)\)',text):
            self.calendar_date=m[1]
            self.emit('unsupported',scene,line,classification='nonvisual_metadata',command=text,
                      reason='Date resource name is resolved by the following calendar call.')
        elif text=='@カレンダー':
            ident=self.calendar_date[-4:]
            day=parse_id(ident);after=self.calendar_date.startswith('SDTB')
            if after:
                assert 0<=self.calendar_weekday<=6
                weekday=(self.calendar_weekday-1)%7
                illustration=7 if weekday==1 and ident not in ['0406','0413'] else weekday
                fields=dict(id='B'+ident,illustration=f'SCLBP{illustration:02d}',
                            label=date_label(day)+'（周'+['一','二','三','四','五','六','日'][weekday]+'）',
                            background='SCLBB00',date_resource='SCLB'+ident+'_ZH',review_day=0,chapter_key=self.chapter_key)
            else:
                assert day in range(14,49),ident
                illustration=day-14 if day<=21 else (day-15)%7+1
                fields=dict(id=ident,illustration=f'SCLAP{illustration:02d}',
                            label=date_label(day)+'（周'+['一','二','三','四','五','六','日'][(day-14)%7]+'）',
                            background='SCLAB00',date_resource='SCLA'+ident+'_ZH')
            self.emit('calendar_start',scene,line,**fields,creates_savepoint=True,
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
        elif text=='@セピア０':
            self.pending_filter='sepia'
            self.emit('unsupported',scene,line,classification='nonvisual_metadata',command=text,
                      reason='Filter parameters [75,30,20,255,8,64,0] bound to the next authored scene transition.',
                      macro_source=dict(file='_CL_forCLANNAD.inc',line=96))
        elif text in ['@キャラ色＿夕＿明','@キャラ色＿夕＿暗','@キャラ色＿基本','@キャラ色＿夕＿暗２','@キャラ色＿夕＿パン屋内','@キャラ色＿夕＿アパート内','@キャラ色＿夕＿アパート外','@キャラ色＿夜','@キャラ色＿曇＿明','@キャラ色＿曇＿暗','@キャラ色＿体育館カーテン']:
            self.character_tone={'@キャラ色＿基本':0,'@キャラ色＿曇＿明':1,'@キャラ色＿曇＿暗':2,'@キャラ色＿夕＿明':3,'@キャラ色＿夕＿暗':4,'@キャラ色＿夕＿暗２':5,'@キャラ色＿夕＿パン屋内':6,'@キャラ色＿夕＿アパート内':7,'@キャラ色＿夕＿アパート外':8,'@キャラ色＿夜':9,'@キャラ色＿体育館カーテン':10}[text]
            self.emit('assign',scene,line,variable='@キャラ色',value=dict(literal=self.character_tone))
        elif text in ['@春原連行＿準備','@春原連行＿小揺れ','@春原連行＿引きずり']:
            motion={'@春原連行＿準備':'reset','@春原連行＿小揺れ':'sway','@春原連行＿引きずり':'drag'}[text]
            self.emit('portrait_motion',scene,line,motion=motion,duration_ms={'reset':0,'sway':96,'drag':880}[motion],
                      gan='SSHREN00',gan_set=1 if motion=='drag' else 0,
                      macro_source=dict(file='seen9077.ss',line={'reset':27,'sway':40,'drag':52}[motion]))
        elif text in ['@名前＿渚＿古河','@呼称＿朋也→渚＿古河','@呼称＿渚→朋也＿岡崎さん']:
            self.emit('assign',scene,line,variable=text,value=dict(literal=1))
        else:raise ValueError(f'Unresolved active source: {scene}:{line} {text}')
        if scene=='seen7500' and line==1661:
            # Keep the released boundary event as a harmless fall-through,
            # so existing mid-transition cursors retain their ordinal.
            self.emit('goto',scene,line,target=len(self.steps)+1)
        self.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=len(self.steps)-before))

    @staticmethod
    def cache_path():
        # Reachability grows with each day. Cache the exact compiler inputs,
        # including implementation and original sources, so export and the
        # independent validators can share one completed exploration.
        inputs = [*Path(__file__).parent.glob('chapter_*.py'), Path(__file__),
                  Path(__file__).with_name('export_timeline.py'),
                  Path(__file__).with_name('parse_opening_direction.py'),
                  PREFIX_STORY, PREFIX_SCORE,
                  *(BASE/'tools/chapter-explorer').rglob('*.rs'),
                  BASE/'tools/chapter-explorer/Cargo.toml',BASE/'tools/chapter-explorer/Cargo.lock',
                  BASE/'assets/direction/legacy-v5-fingerprints.json',
                  *SOURCE.glob('*.ss'), *SOURCE.glob('*.inc'),
                  *(BASE/'reference/original/localization').glob('text*.csv'),
                  *(BASE/'reference/original/scripts/dialogue-zh').glob('*.json')]
        legacy=json.loads((BASE/'assets/direction/legacy-v5-fingerprints.json').read_text())
        inputs += [BASE/'assets/direction'/r['baseline'] for r in legacy]
        digest=hashlib.sha256()
        for path in sorted(set(inputs)):
            digest.update(str(path.relative_to(BASE)).encode());digest.update(path.read_bytes())
        return BASE/'artifacts/chapter-compiler-cache'/f'{digest.hexdigest()}.json'

    def result(self):
        cache=self.cache_path()
        if cache.is_file():
            data=json.loads(cache.read_text())
            self.timeline_message_links={tuple(row) for row in data['message_links']}
            self.story,self.score=data['story'],data['score']
            self.nodes,self.steps=self.story['nodes'],self.score['steps']
            return self.story,self.score
        story,score=self._result()
        cache.parent.mkdir(parents=True,exist_ok=True)
        temporary=cache.with_suffix('.tmp')
        temporary.write_text(json.dumps(dict(story=story,score=score,message_links=sorted(self.timeline_message_links,key=lambda r:(r[0],r[1],r[2] or -1))),ensure_ascii=False)+'\n')
        temporary.replace(cache)
        return story,score

    def _result(self):
        # Prefix ends exactly at @mes(680); preserve its existing voices and IDs.
        self.compile('seen0414',first=222)
        for scene in [s for s in SCENES if s not in {*MAIN_DAYS, 'seen3415'}]:
            self.functions[scene]=len(self.steps)
            self.background='BG021B' if scene in ['seen4415','seen2415'] else 'CURRENT'
            self.filter_mode,self.pending_filter='none',None
            if scene in SOURCE_RANGES:
                for first,last in SOURCE_RANGES[scene]:
                    self.compile(scene,first=first,last=last)
                    if (scene,last) in [('seen7400',3934),('seen7400',5487),('seen7600',1787)]:
                        self.emit('goto',scene,last,target=len(self.steps)+1)
                if scene in ['seen7500','seen7400','seen7600','seen6444']:
                    last=SOURCE_RANGES[scene][-1][1]
                    self.ends.append(self.emit('goto',scene,last,target=0,next_scene=scene+':bounded-end'))
            elif scene=='seen0001':
                from chapter_commands import special_performances
                special_performances(self)
            else:self.compile(scene)
        for call,scene,entry in self.calls:call['target']=self.labels[(scene,f'#Z{entry:02d}')]
        for step in self.ends:step['target']=len(self.steps)
        for step,label in self.fixups:step['target']=self.labels[label]
        self.score.update(version=2,scope='Complete April 14–27 with April 28 route boundaries, called character events, fantasy world 1–6, six Fuko pranks and date-bounded Mei/Kappei/Nagisa departure entries.',
                          transitions={str(k):v for k,v in self.effects.items() if k in {s['effect_id'] for s in self.steps if s['kind']=='scene'}})
        # Explore actual choices at their gates. Memoize converged VM states;
        # a flat Cartesian product would multiply mutually exclusive menus.
        fixtures=[{'@ラップ回数':rap} for rap in range(8)]
        fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@春原変形レベル':level}) for level in range(3)]
        fixtures += [dict({'@ラップ回数':0,'@智代コンボパーフェクト':1,'@トゥルーエンドを見た':1,'@風子マスター':1,'@春原変形レベル':level}) for level in range(3)]
        from chapter_explore import explore
        exploration=explore(self.steps,fixtures)
        routes,edges,states,choices_at,choice_targets=(exploration[k] for k in ['routes','edges','states','choices_at','choice_targets'])
        dated_routes=exploration['dated_routes']
        self.timeline_message_links=exploration['message_links']
        from export_timeline import choice_id
        # A menu can immediately open another menu without a dialogue line
        # (Yukine's "choose someone else"). Retain those actual VM edges too.
        self.score['menu_links']=[dict(owner=owner,option_id=option,next_menu_id=choice_id(self.steps[pc]),next_source=self.steps[pc]['source'])
                                  for owner,option,pc in sorted(exploration['menu_links'])]
        self.score['menu_entries']=[dict(owner=owner,menu_id=choice_id(self.steps[pc]),source=self.steps[pc]['source'])
                                    for owner,pc in sorted(exploration['menu_entries'])]
        terminal_messages=exploration['terminal_messages']
        menu_options={(owner,option) for owner,option,_ in exploration['menu_links']}
        assert all((owner,option) in choice_targets or (owner,option) in menu_options
                   for owner,options in choices_at.items() for option in options), 'Choice has no observed message or following menu'
        completed,max_choices,executed=(exploration[k] for k in ['completed','maximum_choices','executed_events'])
        from chapter_scope import remove_dormant
        self.steps,self.nodes,excluded=remove_dormant(self.steps,self.nodes,routes)
        self.score['steps']=self.steps
        for node in self.nodes:
            state=states[node['id']];node.update(background=state['background'],portraits=state['portraits'])
            node['music_resource']=state['music']
            node['alternatives']=sorted(edges.get(node['id'],()))
            node['next']=node['alternatives'][0] if node['alternatives'] else None
            if node['id'] in choices_at:
                node['choices']=[dict(text=o['text'],target=sorted(choice_targets.get((node['id'],ident),{node['id']}))[0])
                                 for ident,o in choices_at[node['id']].items()]
                node['next']=None
        self.story.update(id='clannad-april14-and-april15-two-scenes-v5',title='四月十四日—四月二十七日',
                          scope=self.score['scope'],nodes=self.nodes)
        routes['chapter1.02520']=dict(initial_flags={'@ラップ回数':1},choices=[0],day=14)
        self.score['review_routes']=routes
        self.score['dated_review_routes']=dated_routes
        self.score['terminal_messages']=sorted(terminal_messages)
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
            compatible=dict(fingerprint=revision['fingerprint'],cursors=cursors)
            if any(s.get('node_id')=='misae.10006200' for s in old['steps']):
                compatible['finished_cursors']={'misae.10006200':new_groups[('seen7500.ss',1661)][-1]+1}
            # A terminal jump goes to the score's end, which may physically
            # follow deferred functions. Resume its logical chapter boundary.
            for step in old['steps']:
                if step['kind']=='goto' and step.get('next_scene') and step['target']==len(old['steps']):
                    for index in new_groups[(step['source']['file'],step['source']['line'])]:
                        if self.steps[index]['kind']=='chapter':compatible['finished_cursor']=index+1
            from chapter_compat import finished_continuations
            continuations=finished_continuations(old,self.steps,new_groups,terminal_messages)
            if continuations:compatible.setdefault('finished_cursors',{}).update(continuations)
            self.score['compatible_revisions'].append(compatible)
        self.score['coverage']=dict(message_count=len(self.nodes),event_count=len(self.steps),
                                   by_kind=dict(Counter(s['kind'] for s in self.steps)),
                                   explorer_backend='rust' if __import__('os').environ.get('CLANNAD_CHAPTER_EXPLORER')!='python' else 'python',explorer_batches=exploration['batches'],conditional_liveness_tables=exploration['conditional_liveness_tables'],initial_flag_fixtures=len(fixtures),explored_states=exploration['explored_states'],executed_events=executed,completed_paths=completed,
                                   maximum_choices_per_path=max_choices,all_messages_reachable=True,unresolved_visual=[],
                                   excluded_source_messages=excluded,
                                   active_source_lines=self.coverage)
        self.score['sources'] += [dict(file=s+'.ss',sha256=sha(SOURCE/(s+'.ss'))) for s in SCENES+['seen9054','seen9071','seen9072','seen9073','seen9077','seen9078'] if s!='seen0414']
        self.score['limitations']=['Bounded compiler for this authored scope, not a general Siglus VM.',
                                  'Native wipe 101 is a deterministic dissolve adaptation; timing and source ID retained.',
                                  'Comedy rotation, flight and combo graphics are native adaptations of seen0001/seen9071, not asserted original-engine pixel parity.',
                                  'Quake 013 uses source wait/period/amplitudes with a deterministic native offset.']
        return self.story,self.score


def apply_tv_ending(score):
    steps = score['steps']
    song = next(i for i, row in enumerate(steps)
                if row.get('node_id') == 'after-story.19140440')
    # Keep the four narration bookmarks and all released save cursors. Normal
    # playback continues without a click or the former still-image lead-in.
    for row in steps[song:song + 3]:
        assert row['kind'] == 'message'
        row['wait_for_input'] = False
    start = next(i for i in range(song, len(steps)) if steps[i]['kind'] == 'true_credits')
    assert steps[start - 1]['resource'] == 'BGM34' and steps[start - 3]['kind'] == 'cursor'
    steps[start - 1]['resource'] = 'TV_ENDING'
    for i, replacement in enumerate([
        dict(kind='clear_message'), dict(kind='window', show=False, animation_ms=0),
        dict(kind='window', reset_time=True), dict(kind='goto', target=start - 3),
    ], song + 4):
        steps[i] = dict(**replacement, source=steps[i]['source'])
    score['compatible_revisions'].append(dict(fingerprint='35e5fa7a9ffa0b43', identity_through=199885))


def main():
    from school_ending_completion import add_inherited_message_links, build_chapter
    compiler=Compiler()
    story,score,message_links=build_chapter(compiler)
    from import_bilingual_text import localize_after_story_speakers
    localize_after_story_speakers(story,score)
    add_inherited_message_links(story,score,message_links)
    (BASE/'assets/direction/school-ending-completion-message-links.json').write_text(
        json.dumps(sorted(message_links,key=lambda row:(row[0],row[1],row[2] or -1)),ensure_ascii=False,indent=2)+'\n')
    links_by_option={}
    for link in message_links:
        if link[2] is not None:links_by_option.setdefault(link[2],[]).append(link)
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
                     ('课间与藤林椋','chapter2.ryou.02002020'),
                     ('录音带的第二天','chapter2.03640'),('没有录音的早晨','chapter2.06040'),
                     ('旧校舍 · 翘课','chapter2.kotomi.03000010'),('空教室的午睡','chapter2.kotomi.03000060'),
                     ('图书室 · 一之濑琴美','chapter2.kotomi.03000490'),
                     ('午休的教室','chapter2.06400'),('拥挤的食堂','chapter2.05760'),
                     ('春原被拖走','chapter2.06010'),('中庭里的渚','chapter2.07680'),
                     ('第五节课之后','chapter2.09120'),('校门前的骚动','chapter2.tomoyo.05000300'),
                     ('办公室外 · 坂上智代','chapter2.tomoyo.05000980'),
                     ('放学后的食堂','chapter2.09300'),('旧校舍里寻找渚','chapter2.09520'),
                     ('空无一人的演剧部','chapter2.09840'),('夕阳下的告别','chapter2.10180'),
                     ('黄昏的樱花坂道','chapter2.10280'),('晚上的学生宿舍','chapter2.10750'),
                     ('宿舍管理员 · 美佐枝','chapter2.10830'),('杂志与填字游戏','chapter2.11420'),
                     ('深夜的谈话','chapter2.12860'),('4月15日 · 一天结束','chapter2.13080')]:
        entries.append(dict(group=1,label=label,detail='第二章 · 4月15日全日',node_id=id))
    branches=[('录音：初次尝试','chapter1.02440'),('录音：不录了','chapter1.02970'),
              ('录音：多周目选项','chapter1.02520')]
    for i,id in enumerate([2610,2650,2700,2740,2770,2810,2860],1):
        branches.append((f'即兴录音 · 第{i}种',f'chapter1.{id:05d}'))
    branches += [('椋：选择之前','chapter2.ryou.02002430'),
                 ('椋：道歉','chapter2.ryou.02002480'),('椋：不当回事','chapter2.ryou.02003180')]
    branches += [('录音后 · 翘课或上课','chapter2.04830'),('没录音 · 翘课或上课','chapter2.06340'),
                 ('琴美：便当的选择','chapter2.kotomi.03001260'),('琴美：吃一点','chapter2.kotomi.03001310'),
                 ('琴美：拒绝便当','chapter2.kotomi.03001600'),('渚：前往中庭或离开','chapter2.07620'),
                 ('渚：留下来继续听','chapter2.08580'),('渚：放学后是否寻找','chapter2.09430'),
                 ('渚：放学后不去找','chapter2.10350'),('智代：围观或避开','chapter2.tomoyo.05000150'),
                 ('智代：离开教室','chapter2.tomoyo.05000240'),('智代：是否有兴趣','chapter2.tomoyo.05000590'),
                 ('智代：不感兴趣','chapter2.tomoyo.05000650'),('美佐枝：是否搭话','chapter2.10880'),
                 ('美佐枝：给予建议','chapter2.10930'),('美佐枝：不搭话','chapter2.11400')]
    for i,id in enumerate([3850,3890,3940,3970,4000,4040,4090],1):
        branches.append((f'次日录音反应 · 第{i}种',f'chapter2.{id:05d}'))
    for label,id in branches:entries.append(dict(group=2,label=label,detail='按原版条件重建的检查路径',node_id=id))
    # Keep the daily navigation compact and put the older branch-only list last.
    for entry in entries:
        if entry['group']==2:entry['group']=5
    metadata=json.loads((BASE/'assets/story/timeline-scenes.json').read_text())
    def belongs(ident,day):
        return score['review_routes'][ident]['day']==day or f'{day}:{ident}' in score['dated_review_routes']
    for day,first in [(16,'chapter3.13160'),(17,'chapter4.21720'),(18,'chapter5.29550'),
                      (19,'chapter6.32980'),(20,'chapter7.36390'),(21,'chapter8.37550'),(22,'chapter9.39910'),
                      (23,'chapter10.45060'),
                      (24,'chapter11.51560'),
                      (25,'chapter12.57130'),
                      (26,'chapter13.64820'),
                      (27,'mei.07018670'),
                      (28,'chapter15.68140'),
                      (29,'chapter16.73400'),
                      (30,'chapter17.fuko.04056670'),
                      (31,'chapter18.fuko.04063990'),
                      (32,'chapter19.fuko.04067910'),
                      (33,'chapter20.fuko.04071110'),
                      (34,'chapter21.fuko.04077550'),
                      (35,'chapter22.fuko.04078790'),
                      (36,'chapter23.fuko.04079910'),
                      (37,'chapter24.fuko.04081670'),
                      (38,'chapter25.fuko.04083930'),
                      (39,'chapter26.tomoyo.05066640'),
                      (40,'chapter27.tomoyo.05068760'),
                      (41,'chapter28.fuko.04084230'),
                      (42,'chapter29.fuko.04091690'),
                      (43,'chapter30.fuko.04092400'),
                      (44,'chapter31.fuko.04094180'),
                      (45,'chapter32.fuko.04096890'),
                      (46,'chapter33.fuko.04099360'),
                      (47,'chapter34.fuko.04104980'),
                      (48,'chapter35.fuko.04106690')]:
        group=day-14 if day<=18 else day-12
        has_calendar=any(s['kind']=='calendar_start' and s['id']==date_id(day) for s in score['steps'])
        entries.append(dict(group=group,label=date_label(day)+(' · 日期标题' if has_calendar else ' · 开始当日剧情'),detail='完整日期过场，然后继续当天剧情' if has_calendar else '按原脚本进入当天剧情，无日期动画',node_id=first,**({'calendar':date_id(day)} if has_calendar else {})))
        selected=set()
        for section in sorted(metadata['scenes'],key=lambda s:0 if 'fantasy' in s['route_tags'] else 1):
            ident=section['entry_message']
            if ident in selected or not belongs(ident,day):continue
            selected.add(ident)
            entries.append(dict(group=group,label=section['title'],detail=date_label(day)+' · 场景检查',node_id=ident))
        for step in score['steps']:
            if step['kind']!='choice':continue
            option_ids={o['text_id'] for o in step['options']}
            links=[link for option in option_ids for link in links_by_option.get(option,[])]
            if any(o.get('level_variable') for o in step['options']):
                by_id={n['id']:n for n in story['nodes']}
                links=[r for r in links if by_id[r[0]]['source']['scene']+'.ss'==step['source']['file']]
            owners=sorted({r[0] for r in links})
            for ident in owners:
                if not belongs(ident,day) or ident in selected:continue
                selected.add(ident)
                entries.append(dict(group=group,label='选择 · '+step['options'][0]['text'][:10],detail=' / '.join(o['text'] for o in step['options'])[:24],node_id=ident))
            for option in step['options']:
                targets=sorted({r[1] for r in links if r[2]==option['text_id']})
                for ident in targets:
                    if not belongs(ident,day) or ident in selected:continue
                    selected.add(ident)
                    entries.append(dict(group=group,label='选项 · '+option['text'][:10],detail=date_label(day)+' · 选择后的剧情',node_id=ident))
    for key, section in score.get('chapter_sections',{}).items():
        if section.get('calendar'):
            entries.append(dict(group=section['review_group'],label=section['title']+' · 日期标题',detail='原作日期过场',node_id=section['first_message'],calendar=section['calendar']))
        for anchor in metadata['scenes']:
            if anchor['date']==key:
                entries.append(dict(group=section['review_group'],label=anchor['title'],detail=section['title'],node_id=anchor['entry_message']))
    art_entries=json.loads((BASE/'assets/story/art-review-checkpoints.json').read_text())
    by_id={n['id']:n for n in story['nodes']}
    for entry in art_entries:
        node=by_id[entry['node_id']]
        assert entry['resource'] in node.get('portraits',[]) or entry['resource']==node.get('background'),entry
    entries.extend(art_entries)
    ids={n['id'] for n in story['nodes']}
    assert all(e['node_id'] in ids for e in entries),[e for e in entries if e['node_id'] not in ids]
    from export_timeline import build_timeline, write_timeline
    apply_tv_ending(score)
    timeline=build_timeline(story,score,metadata,message_links)
    from import_bilingual_text import write_catalogue
    write_catalogue(story, score)
    for path,data in [('assets/story/opening.json',story),('assets/direction/opening.json',score),('assets/story/checkpoints.json',entries)]:
        # Keep new active scores below GitHub's per-file limit; older frozen
        # chapter exports retain their original bytes and formatting.
        options=dict(ensure_ascii=False,separators=(',',':')) if path=='assets/direction/opening.json' else dict(ensure_ascii=False,indent=2)
        (BASE/path).write_text(json.dumps(data,**options)+'\n')
    write_timeline(timeline)
    print(json.dumps(score['coverage'] | {'active_source_lines':'retained in score'},ensure_ascii=False,indent=2))


if __name__=='__main__':main()
