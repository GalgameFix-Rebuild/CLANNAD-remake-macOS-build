"""Bounded native adaptation of the authored seen9071 combo commands."""
import re

HITS='@智代コンボヒット数'
HEIGHT='@智代コンボ高さ現在'
LIMIT='@智代コンボ高さ限界'

def apply(flags,action):
    if action in ['start','start_solo']:
        flags.update({HITS:0,HEIGHT:0,LIMIT:-140,'@智代コンボチェーン数':0})
    elif action in ['weak','medium','special_a','special_b','special_b_silent']:
        flags[HITS]=flags.get(HITS,0)+1
        flags[HEIGHT]=max(flags.get(HEIGHT,0)-20,flags.get(LIMIT,-140))
    elif action=='raise_limit':flags[LIMIT]=flags.get(LIMIT,-140)-140
    elif action=='chain':flags['@智代コンボチェーン数']=flags.get('@智代コンボチェーン数',0)+1
    elif action=='close_counter':
        flags['@智代コンボ最高ヒット数']=max(flags.get('@智代コンボ最高ヒット数',0),flags.get(HITS,0))


def expand(c,scene,line,text):
    names={'開始':'start','開始（春原のみ）':'start_solo','終了':'end','非表示':'hide',
           '弱':'weak','中':'medium','特Ａ０':'special_a','特Ａ１':'special_a','特Ｂ０':'special_b_silent','特Ｂ１':'special_b','特Ｂ２':'special_b',
           'ヒット数クローズ（判定あり）':'close_counter','ヒット数オープン':'open_counter',
           'チェーン':'chain','春原接近':'approach','春原蹴返':'kickback','春原回避':'dodge','春原瞬消':'vanish',
           '高さ限界＋１':'raise_limit','キャラスライド開始':'slide_start',
           'キャラスライド終了':'slide_end','キャラスライド待ち':'slide_wait'}
    name=text.removeprefix('@智代コンボ').split('(')[0]
    if name in ['高さ限界Ａ','高さ限界Ｂ','高さ限界Ｃ']:
        c.emit('assign',scene,line,variable=LIMIT,value=dict(literal=-140*(['高さ限界Ａ','高さ限界Ｂ','高さ限界Ｃ'].index(name)+1)))
        return
    action=names[name]
    label=''
    if m:=re.search(r'@mes_str\((\d+)',text):label=c.translations[int(m[1])]
    if getattr(c,'effect_only_combo_voices',False) and action in ['weak','medium','special_a','special_b','special_b_silent']:
        # These source KOE calls voice the impact caption, not a later
        # narrative message. Existing compiled chapters retain their data.
        if c.steps[-1]['kind']=='voice':
            c.steps[-1]['effect_only']=True
            c.pending_voice=None
    resource=re.search(r'\((CG\w+)\)',text)
    c.emit('combo',scene,line,action=action,text=label,resource=resource[1].upper() if resource else None,
           macro_source=dict(file='seen9071.ss',entry=19 if name=='特Ｂ２' else {'start':0,'start_solo':1,'end':2,'hide':3,
             'weak':12,'medium':13,'special_a':15,'special_b':18,'special_b_silent':17,'vanish':29,'open_counter':20,
             'close_counter':24,'chain':25,'approach':26,'kickback':27,'dodge':28,
             'slide_start':30,'slide_end':31,'slide_wait':32,'raise_limit':11}[action]))
    if action in ['weak','medium','special_a','special_b','special_b_silent']:
        if action=='special_b':
            # Z19 is the bear variant of Z18: same original voiced grunt and
            # Z17 impact, with the bear already present in the source scene.
            c.emit('voice','seen9071',615 if name=='特Ｂ２' else 599,clip_id='241801560',voice_id='241801560',actor_code=3)
        c.emit('sound',scene,line,resource='DOGUSI',channel=0)
        c.emit('shake',scene,line,pattern=1)
        duration=150 if action=='weak' else 480
        if action.startswith('special_'):
            c.emit('flash',scene,line,color=[255,255,255],duration_ms=32)
            duration+=1032 if action=='special_a' else 832
        c.emit('wait',scene,line,duration_ms=duration,interruptible=action!='weak')
    elif action in ['slide_wait','approach','kickback','dodge','chain']:
        duration={'slide_wait':1220,'approach':500,'kickback':500,'dodge':1000,'chain':800}[action]
        c.emit('wait',scene,line,duration_ms=duration,interruptible=True)
