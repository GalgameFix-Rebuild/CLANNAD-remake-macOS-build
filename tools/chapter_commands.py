"""Source-bound commands first used during April 16–18.

The compiler retains original command locations and expands blocking times;
the native director owns the corresponding resumable visual state.
"""
import re
import subprocess
from functools import lru_cache

@lru_cache
def voice_duration(base,ident):
    path=base/f'reference/original/audio/voice/z{ident[:4]}_{int(ident[4:])}.ogg'
    result=subprocess.check_output(['ffprobe','-v','error','-show_entries','format=duration','-of','default=noprint_wrappers=1:nokey=1',str(path)],text=True)
    return round(float(result)*1000)


def command(c,scene,line,text):
    def emit(kind,**kw):return c.emit(kind,scene,line,**kw)
    def metadata(reason):emit('unsupported',classification='nonvisual_metadata',command=text,reason=reason)
    def pcm_play(resource, channel):
        getattr(c, 'pcm_loop_resources', {}).pop(channel, None)
        extra = dict(resumable=True) if resource in getattr(c, 'resumable_pcm', set()) else {}
        emit('sound', resource=resource, channel=channel, **extra)
    if m:=re.fullmatch(r'@KOE2\((\d+),(\d+)\)',text):
        ident=f'{int(m[1]):09d}';c.pending_voice=None;c.last_voice_id=ident
        emit('voice',clip_id=ident,voice_id=ident,actor_code=int(m[2]),effect_only=True,macro_source=dict(file='seen9600.ss',entry=1))
    elif text=='@モノクロフィルターOFF':
        c.pending_filter='none'
    elif m:=re.fullmatch(r'@フリーダークフィルター\((\d+)\)',text):
        amount=int(m[1]);assert 0<=amount<=255
        c.pending_filter=f'dark:{amount}'
    elif m:=re.fullmatch(r'@BOXDARK\((\d+),(\d+)\)',text):
        alpha=int(m[1])*int(m[2]);assert 0<=alpha<=255
        emit('background_overlay',resource='KURO',alpha=alpha,macro_source=dict(file='_CL_forCLANNAD.inc',line=676))
    elif m:=re.fullmatch(r'@BGCHR2?\(([^)]+)\)',text,re.I):
        args=[a.strip() for a in m[1].split(',')]
        count=2 if text.upper().startswith('@BGCHR2(') else 1
        if count==2:
            args += ['-243','0','255','243','0','255'][max(0,len(args)-4):]
            assert len(args)==10,(scene,line,text)
            bg,effect,a,b,x1,y1,tr1,x2,y2,tr2=args
            assert int(y1)==int(y2)==0,(scene,line,'Original macro ignores y parameters')
            placements=[dict(resource=a.upper(),x=int(x1),alpha=int(tr1)),dict(resource=b.upper(),x=int(x2),alpha=int(tr2))]
        else:
            args += ['0','255'][max(0,len(args)-3):]
            assert len(args)==5,(scene,line,text)
            bg,effect,a,x,tr=args;placements=[dict(resource=a.upper(),x=int(x),alpha=int(tr))]
        assert all(0<=p['alpha']<=255 for p in placements)
        c.background=bg.upper()
        c.filter_mode,c.pending_filter=c.pending_filter or 'none',None
        c.scene(scene,line,int(effect),portraits=[p['resource'] for p in placements],resource=c.background,update_background=True)
        c.steps[-1]['composition']=dict(portraits=placements)
    elif m:=re.fullmatch(r'@BG_ON_BG\((\w+),(\d+),(\w+),(\d+)\)',text,re.I):
        bg,effect,overlay,tr=m.groups();assert 0<=int(tr)<=255
        c.background=bg.upper();c.scene(scene,line,int(effect),resource=c.background,update_background=True)
        c.steps[-1]['composition']=dict(background_overlay=dict(resource=overlay.upper(),alpha=int(tr)))
    elif m:=re.fullmatch(r'@shake\((\d+)\)',text,re.I):
        emit('shake',pattern=int(m[1]),macro_source=dict(file='_CL_forCLANNAD.inc',line=100))
    elif m:=re.fullmatch(r'@加算フェードアウト\((\d+)\)',text):
        duration=int(m[1])
        emit('additive_white',duration_ms=duration,reverse=False,show=True,macro_source=dict(file='_CL_forCLANNAD.inc',line=1005))
        emit('wait',duration_ms=duration,interruptible=True)
        # At full additive white, the following FG transition starts from SIRO.
        c.scene(scene,line,0,resource='SIRO',close=True,update_background=True)
    elif m:=re.fullmatch(r'@加算フェードイン\((\w+),(\d+)\)',text):
        resource,duration=m[1].upper(),int(m[2])
        c.background=resource
        c.scene(scene,line,0,resource=resource,close=True,update_background=True)
        emit('additive_white',duration_ms=duration,reverse=True,show=True,macro_source=dict(file='_CL_forCLANNAD.inc',line=1016))
        emit('wait',duration_ms=duration,interruptible=True)
        emit('additive_white',duration_ms=0,reverse=False,show=False)
    elif m:=re.fullmatch(r'counter\[(\d+)\]\.start_real',text):
        emit('clock_start',index=int(m[1]))
    elif m:=re.fullmatch(r'counter\[(\d+)\]\.wait\((\d+)\)',text):
        emit('clock_wait',index=int(m[1]),target_ms=int(m[2]))
    elif m:=re.fullmatch(r'@GMES_DISP_A\((\d+),\$filename_translate\((KTC\d+_\d+)\),([\d+]+),([\d+]+),(\d+),(\d+)\)',text):
        coordinate=lambda v:sum(map(int,v.split('+')))
        emit('graphic_caption',index=int(m[1]),resource=m[2],x=coordinate(m[3]),y=coordinate(m[4]),duration_ms=int(m[5]),replace=bool(int(m[6])))
        emit('wait',duration_ms=int(m[5]),interruptible=True)
    elif text=='@GMES_DISP_A(0,"",0,0,3000,1,SIRO)':
        # Background crossfade retains the birthday caption until the next FG.
        c.scene(scene,line,5,resource='SIRO',close=True,update_background=True)
        emit('graphic_caption',index=6,resource='KTC06_01',x=638,y=441,duration_ms=0,replace=True)
    elif m:=re.fullmatch(r'@GMES_CLS_ALL\((\d+)\)',text):
        emit('caption_clear',duration_ms=int(m[1]))
        emit('wait',duration_ms=int(m[1]),interruptible=True)
    elif text in ['@WAIP_ANM_SO_SET(@ON)','@WAIP_ANM_SO_RESET']:
        metadata('Original per-transition animation preference override; native authored transitions are always timed and resumable.')
    elif m:=re.fullmatch(r'@プレイデータ＿セーブ\((@\w+)\)',text):
        # Reserved IDs identify adapted system labels, not original story option rows.
        emit('choice',variable='@プレイデータ＿選択',system_dialog=True,options=[dict(text='保存学园篇数据，保留至 After Story',text_id=99005141,japanese_text='学園編のプレイデータを保存する'),dict(text='不保存本次学园篇数据',text_id=99005142,japanese_text='今回のプレイデータを保存しない')],macro_source=dict(file='_CL_forCLANNAD.inc',line=1170))
        branch=emit('branch',left=dict(variable='@プレイデータ＿選択'),op='==',right=dict(literal=0),false_target=0)
        emit('assign',variable=m[1],value=dict(literal=1));skip=emit('goto',target=0)
        branch['false_target']=len(c.steps);emit('assign',variable=m[1],value=dict(literal=0));skip['target']=len(c.steps)
    elif text=='@プレイデータ＿保存しました':
        metadata('Original save-result acknowledgement; carry flags are preserved by the native ending autosave, without the original engine dialog.')
    elif re.match(r'\$disp_centering_mojiobj\(@mes_str\((11030050|11032270),',text):
        emit('graphic_caption',index=10,resource='KAPPEI_THANKS' if '11030050' in text else 'KAPPEI_REUNION',x=640,y=480,duration_ms=5100,replace=True)
    elif scene=='seen7600' and (8862<=line<=8868 or 9657<=line<=9663) and (text.startswith('front.object[') or text=='disp'):
        if text.endswith('.tr_eve.wait'):
            emit('wait',duration_ms=5100,interruptible=False)
        else:
            metadata('Centered thank-you caption fade is retained by the native graphic-caption event.')
    elif text in ['script.start_auto_mode','script.end_auto_mode']:
        c.source_auto_mode=text=='script.start_auto_mode'
        metadata('Source automatic block uses its authored message and following timed wait.')
    elif text=='@KOTOMI_EPILOGUE':
        emit('graphic_caption',index=0,resource='KOTOMI_CARD',x=1000,y=650,duration_ms=1000,replace=True,macro_source=dict(file='_CL_forCLANNAD.inc',line=1222))
    elif text=='@ファイナルヒトデ使い・風子':
        emit('window',show=False)
        emit('fuko_teaser',show=True,text=c.translations[17000040],japanese='『ファイナルヒトデ使い・風子』',duration_ms=640,
             text_id=17000040,macro_source=dict(file='seen9074.ss',entry=2))
        emit('wait',duration_ms=640,interruptible=False)
        emit('message_gate')
        emit('fuko_teaser',show=False,text='',japanese='',duration_ms=640,
             macro_source=dict(file='seen9074.ss',entry=2))
    elif text=='@You_Are_Die!':
        # seen9074 #Z01 corrects the legacy macro's name to You Are Dead!.
        # The two counter waits are absolute 260/520 ms source timings.
        emit('window',show=False)
        emit('death_title',show=True,macro_source=dict(file='seen9074.ss',entry=1))
        emit('wait',duration_ms=260,interruptible=False)
        emit('wait',duration_ms=260,interruptible=False)
        emit('message_gate')
        emit('death_title',show=False,macro_source=dict(file='seen9074.ss',entry=1))
    elif text in ['@SET_MOUSECURSOR_OFF','@SET_MOUSECURSOR_ON']:
        emit('cursor',visible=text.endswith('_ON'))
    elif m:=re.fullmatch(r'mov\.play_wait(_key)?\("OP00"\)',text):
        emit('movie',show=True,resource='OP00',duration_ms=152818)
        emit('music',resource='OP00',fade_ms=0,looping=False)
        emit('wait',duration_ms=152818,interruptible=bool(m[1]))
        emit('movie',show=False,resource='OP00',duration_ms=152818)
        emit('music_fade',duration_ms=0)
    elif text=='@旅の記憶（再生Ｃ）':
        from chapter_memories import expand
        expand(c,scene,line)
    elif text=='FARCALL(seen9999,01)':
        from chapter_true_credits import expand
        expand(c,scene,line)
    elif text=='FARCALL(seen9999,00)':
        emit('route_credits',show=True,macro_source=dict(file='seen9999.ss',line=8))
        emit('music',resource='BGM33',fade_ms=4000,looping=False)
        branch=emit('branch',left=dict(variable='@スタッフロール見た'),op='==',right=dict(literal=1),false_target=0)
        emit('wait',duration_ms=154000,interruptible=True)
        skip=emit('goto',target=0)
        branch['false_target']=len(c.steps)
        emit('wait',duration_ms=154000,interruptible=False)
        skip['target']=len(c.steps)
        emit('route_credits',show=False,macro_source=dict(file='seen9999.ss',line=254))
        emit('cursor',visible=True,macro_source=dict(file='seen9999.ss',line=258))
        c.scene(scene,line,0,resource='SIRO',close=True)
        emit('assign',variable='@スタッフロール見た',value=dict(literal=1))
        emit('assign',variable='@スタッフロール後も続く',value=dict(literal=0))
    elif text in ['@光ゲット＿制服','@光ゲット＿私服','@光ゲット＿作業服']:
        emit('light_gain',show=True,resource={'@光ゲット＿制服':'SHGET00','@光ゲット＿私服':'SHGET01','@光ゲット＿作業服':'SHGET02'}[text],macro_source=dict(file='seen9079.ss',line=67))
        emit('wait',duration_ms=5100,interruptible=False)
        emit('sound',resource='HGET',channel=0)
        emit('wait',duration_ms=4800,interruptible=False)
        # Original PCMSTOP follows here; HGET is 3000 ms and has already ended.
        emit('light_gain',show=False)
        c.scene(scene,line,0,resource='SIRO',close=True)
    elif text=='@光プット＿風子のために':
        emit('light_release',show=True,macro_source=dict(file='seen9079.ss',line=389))
        emit('wait',duration_ms=1300,interruptible=False)
        emit('sound',resource='HUSE',channel=0)
        emit('wait',duration_ms=2800,interruptible=False)
        emit('light_release',show=False)
    elif text=='FARCALL(seen9999,02)':
        emit('baseball_credits',show=True,macro_source=dict(file='seen9999.ss',line=712))
        emit('music',resource='BGM33',fade_ms=0,looping=False)
        emit('wait',duration_ms=139000,interruptible=True)
        emit('baseball_credits',show=False,macro_source=dict(file='seen9999.ss',line=990))
        emit('music_fade',duration_ms=0)
        emit('assign',variable='@野球エンド見た',value=dict(literal=1))
    elif text in ['@RETURNMENU_NOFADEOUT','RETURNMENU']:
        c.ends.append(emit('goto',target=0,next_scene=scene+':ending'))
    elif text in ['@呼称＿朋也→公子＿伊吹さん','@呼称＿朋也→公子＿伊吹先生']:
        teacher=text.endswith('伊吹先生')
        emit('assign',variable='@呼称＿朋也→公子＿伊吹先生',value=dict(literal=int(teacher)),
             macro_source=dict(file='_CL_forCLANNAD.inc',line=376 if teacher else 375))
    elif text=='@@勝平の名前判明' or text in ['@名前＿渚＿渚','@呼称＿朋也→渚＿渚','@呼称＿渚→朋也＿朋也くん']:
        emit('assign',variable=text,value=dict(literal=1))
    elif text in ['@PUSH_GF_SV_KOEDONTSTOP','@POP_GF_SV_KOEDONTSTOP','@SET_CFET_MOD_KOEDONTSTOP(@ON)']:
        emit('voice_scene_policy',action={'@PUSH_GF_SV_KOEDONTSTOP':'push','@POP_GF_SV_KOEDONTSTOP':'pop','@SET_CFET_MOD_KOEDONTSTOP(@ON)':'preserve'}[text])
    elif text in ['@謎の転校生開始','@謎の転校生終了']:
        emit('transfer_student',show=text.endswith('開始'),text='神秘的转校生',japanese='謎の転校生',duration_ms=4544,
             macro_source=dict(file='seen9073.ss',entry=0 if text.endswith('開始') else 1))
    elif text.startswith('@QUAKE_LR('):
        emit('continuous_shake',amplitude=10,period_ms=100)
    elif text=='@QUAKE_STOP':emit('continuous_shake',amplitude=0,period_ms=100)
    elif m:=re.fullmatch(r'@ヴァイオリン＿ワンショットＡ([0-4０-４])',text):
        level=int(m[1]);x=[10,16,24,32,40][level];y=[-4,-6,-10,-13,-16][level]
        emit('violin_one_shot',amplitude=x,vertical_amplitude=y,period_ms=50,
             duration_ms=1100,decay_ms=250,source_parameters=[x,50,y,50,22,5],
             macro_source=dict(file='_CL_forCLANNAD.inc',line=1034+level))
        emit('assign',variable='@ヴァイオリン＿演奏モード',value=dict(literal=0))
    elif m:=re.fullmatch(r'@ヴァイオリン＿ループＡ([0-4０-４])',text):
        level=int(m[1]);x=[10,16,24,32,40][level];y=[-4,-6,-10,-13,-16][level]
        emit('continuous_shake',amplitude=x,period_ms=50,vertical_amplitude=y,
             macro_source=dict(file='_CL_forCLANNAD.inc',line=1039+level))
        emit('assign',variable='@ヴァイオリン＿演奏モード',value=dict(literal=10+level))
    elif text=='@ヴァイオリン＿停止':
        emit('continuous_shake',amplitude=0,period_ms=50,stop_duration_ms=500,
             macro_source=dict(file='_CL_forCLANNAD.inc',line=1044))
        emit('assign',variable='@ヴァイオリン＿演奏モード',value=dict(literal=0))
    elif text=='@ヴァイオリン＿ぎょんっ！':
        for x,y,period,duration in [(8,-3,40,40),(12,-5,40,40),(40,-16,40,40),(140,-56,50,200)]:
            emit('continuous_shake',amplitude=x,vertical_amplitude=y,period_ms=period,
                 macro_source=dict(file='_CL_forCLANNAD.inc',line=1045))
            emit('wait',duration_ms=duration,interruptible=False)
        emit('continuous_shake',amplitude=0,period_ms=50)
        emit('assign',variable='@ヴァイオリン＿演奏モード',value=dict(literal=0))
    elif text in ['@ゾリオン左上','@ゾリオン右上','@ゾリオン交差']:
        emit('diagonal_beam',direction={'@ゾリオン左上':-1,'@ゾリオン右上':1,'@ゾリオン交差':0}[text],duration_ms=352,
             macro_source=dict(file='seen9072.ss',entry={'@ゾリオン左上':2,'@ゾリオン右上':1,'@ゾリオン交差':3}[text]))
        emit('wait',duration_ms=352,interruptible=True)
    elif text in ['@名前＿秋生＿秋生','@呼称＿早苗→朋也＿岡崎さん','@呼称＿早苗→朋也＿朋也さん']:
        emit('assign',variable=text,value=dict(literal=1))
    elif text.startswith(('@名前比較＿','@名前検索＿')):
        # The official edition fixes the protagonist's name to 岡崎朋也.
        # Compare the Japanese source operands, not localized display strings.
        result=re.search(r',?(@結果[０-９]?)\)$',text)[1]
        words=re.findall(r'@mes_str\(\d+,\s*,([^)]*)\)',text)
        if '一文字すら' in text:
            matched=not any(ch in '岡崎朋也' for ch in 'コスモ斉藤大宇宙太郎')
        elif '苗字名前と' in text:matched=words==['岡崎','朋也']
        else:
            name='岡崎' if '苗字' in text else '朋也'
            matched=words[0] in name if '名前検索' in text else words[0]==name
        emit('assign',variable=result,value=dict(literal=int(matched)),macro_source=dict(file='_CL_forCLANNAD.inc',line=460))
    elif text in ['@幻想世界ウィンドウ()','@通常ウィンドウ()']:
        emit('window',style='fantasy' if '幻想' in text else 'normal')
    elif m:=re.fullmatch(r'@幻想世界ＥＣ(白)?\((\d+)\)',text):
        emit('fantasy_title',number=int(m[2]),white_out=bool(m[1]),macro_source=dict(file='seen9054.ss',line=295 if m[1] else 204))
        emit('wait',duration_ms=1000,interruptible=True)
        emit('fantasy_phase',phase='background')
        emit('wait',duration_ms=1000,interruptible=True)
        emit('fantasy_phase',phase='text')
        emit('wait',duration_ms=800,interruptible=True)
        emit('wait',duration_ms=2000 if m[1] else 3000,interruptible=True)
        if m[1]:
            emit('fantasy_phase',phase='white')
            emit('wait',duration_ms=800,interruptible=True)
        c.background='SIRO' if m[1] else 'KURO'
        c.scene(scene,line,0,resource=c.background,close=True)
    elif text in ['@MESSAGE_JUMP_START','@MESSAGE_JUMP_END']:
        c.message_nowait=text.endswith('START')
        metadata('Source message nowait flag is applied to the subsequent message gate.')
    elif m:=re.fullmatch(r'@WIN_ANM_(MOD|TIME)_SET\((\d+)\)',text):
        emit('window',**({'animation_mode':int(m[2])} if m[1]=='MOD' else {'animation_ms':int(m[2])}))
    elif text in ['@WIN_ANM_MOD_RESET','@WIN_ANM_TIME_RESET']:
        emit('window',**({'reset_mode':True} if 'MOD' in text else {'reset_time':True}))
    elif text in ['@WIN_ANM_OFF','@WIN_ANM_ON']:
        emit('window',animation_mode=0 if text.endswith('OFF') else 1)
    elif text=='@WINDOW_CLOSE_OFF':
        c.close=False
        emit('scene_window',close_window=False)
        metadata('The next scene preserves the current dialogue window.')
    elif text.upper() in ['CLEAR','CLOSE CLEAR']:
        emit('clear_message')
        if text.startswith('CLOSE'):emit('window',show=False)
    elif text=='SIZE':metadata('Reset original message font size to its default; this source span has no preceding size override and the native text is already at its configured default.')
    elif m:=re.fullmatch(r'@MPLAYONESHOT\((\w+)(?:,(\d+))?\)',text,re.I):
        emit('music',resource=m[1].upper(),fade_ms=int(m[2] or 0),looping=False)
    elif text=='@MSTOP':emit('music_fade',duration_ms=0)
    elif m:=re.fullmatch(r'@PCMSTOP(?:\((\d+)\))?',text,re.I):
        channel=int(m[1] or 0)
        resource=getattr(c,'last_pcm_resources',{}).get(channel)
        assert resource in ['SENRITU','KYOFU','UOO','TUNAMI'] or resource in getattr(c,'resumable_pcm',set()) or (resource is not None and getattr(c,'pcm_loop_resources',{}).get(channel)==resource), ('PCM stop requires a saved-clock track',scene,line,channel,resource)
        emit('ambient_fade',channel=channel,duration_ms=100,macro_source=dict(file='_CL_forCLANNAD.inc',line=611))
    elif m:=re.fullmatch(r'@PCMPLAY\((\w+)(?:,\s*(\d+))?(?:,\s*0)?\)\s*TIMEWAIT\((\d+)\)',text,re.I):
        if not hasattr(c,'last_pcm_resources'):c.last_pcm_resources={}
        c.last_pcm_resources[int(m[2] or 0)]=m[1].upper()
        pcm_play(m[1].upper(), int(m[2] or 0))
        emit('wait',duration_ms=int(m[3]),interruptible=False)
    elif m:=re.fullmatch(r'@PCMPLAY\((\w+),(\d+),(\d+)\)',text,re.I):
        if not hasattr(c,'last_pcm_resources'):c.last_pcm_resources={}
        c.last_pcm_resources[int(m[2])]=m[1].upper()
        emit('ambient',resource=m[1].upper(),channel=int(m[2]),fade_ms=int(m[3]),looping=False)
    elif m:=re.fullmatch(r'@PCMPLAY\((\w+)(?:,\s*(\d+))?(?:,\s*0)?\)',text,re.I):
        if not hasattr(c,'last_pcm_resources'):c.last_pcm_resources={}
        c.last_pcm_resources[int(m[2] or 0)]=m[1].upper()
        pcm_play(m[1].upper(), int(m[2] or 0))
    elif m:=re.fullmatch(r'@PCMPLAYLOOP\((\w+),(\d+)(?:,(\d+))?\)',text,re.I):
        if not hasattr(c,'last_pcm_resources'):c.last_pcm_resources={}
        if not hasattr(c,'pcm_loop_resources'):c.pcm_loop_resources={}
        c.last_pcm_resources[int(m[2])]=m[1].upper()
        c.pcm_loop_resources[int(m[2])]=m[1].upper()
        emit('ambient',resource=m[1].upper(),channel=int(m[2]),fade_ms=int(m[3] or 0))
    elif m:=re.fullmatch(r'@PCMFADE\((\d+),(\d+)\)',text,re.I):
        emit('ambient_fade',channel=int(m[1]),duration_ms=int(m[2]))
    elif m:=re.fullmatch(r'@ボタン＿(ぴょん１回|ぴょん２回|ぴょんループ|ぷる１回|ぷる２回|ぷるループ|痙攣ループ|トテテテ|とすん！)\((\w+)\)',text):
        group={'ぴょん１回':0,'ぴょん２回':1,'ぴょんループ':2,'ぷる１回':6,'ぷる２回':7,'ぷるループ':8,'痙攣ループ':9,'トテテテ':10,'とすん！':11}[m[1]]
        emit('botan',resource=m[2].upper(),gan_set=group,looping=group in [2,8,9],
             macro_source=dict(file='seen9078.ss',entry={'ぴょん１回':0,'ぴょん２回':1,'ぴょんループ':2,'ぷる１回':3,'ぷる２回':4,'ぷるループ':5,'痙攣ループ':6,'トテテテ':7,'とすん！':8}[m[1]]))
    elif text=='@ボタン＿止まる':emit('botan_stop')
    elif text.startswith('steam.set_achievement(') or re.fullmatch(r'@アチーブメント\(\d+\)',text):
        metadata('Original platform achievement notification; no Steam dependency in the native remake.')
    elif text=='@風子スキル選択準備':
        metadata('Skill labels read the original level flags when the authored SELBTN is displayed.')
    elif m:=re.fullmatch(r'@風子スキルマスター\(@mes_str\((\d+),\s*,.+\)\)',text):
        ident=int(m[1])
        emit('window',show=False)
        emit('wait',duration_ms=1000,interruptible=False)
        emit('sound',resource='FUFAN00',channel=0)
        emit('wait',duration_ms=200,interruptible=False)
        original=re.search(r'@mes_str\(\d+,\s*,(.+)\)\)',text)[1]
        emit('skill_master',text=c.translations[ident],text_id=ident,japanese=original)
        emit('wait',duration_ms=1000,interruptible=False)
        emit('wait',duration_ms=5000,interruptible=True)
        emit('skill_master_end')
        emit('wait',duration_ms=500,interruptible=False)
    elif text=='@BOXNEGA(0)':emit('screen_negative')
    elif text=='@ゾリオン水平':
        emit('horizontal_beam',duration_ms=352,macro_source=dict(file='seen9072.ss',entry=0))
        emit('wait',duration_ms=352,interruptible=True)
    elif text in ['@春原連行＿準備＿表情','@春原連行＿震える＿２段階＿表情']:
        ready=text=='@春原連行＿準備＿表情'
        emit('portrait_motion',motion='facial_ready' if ready else 'facial2',
             duration_ms=0 if ready else 384,gan='SSHREN10',gan_set=0 if ready else 4,
             macro_source=dict(file='seen9077.ss',line=128 if ready else 184))
    elif text in ['@春原連行＿震える','@春原連行＿震える＿１段階','@春原連行＿震える＿２段階','@春原連行＿震え止まる']:
        variant={'@春原連行＿震える':('tremble0',96,0,64),'@春原連行＿震える＿１段階':('tremble1',512,3,76),
                 '@春原連行＿震える＿２段階':('tremble2',384,4,89),
                 '@春原連行＿震え止まる':('reset',16,6,113)}[text]
        emit('portrait_motion',motion=variant[0],duration_ms=variant[1],gan='SSHREN00',gan_set=variant[2],
             macro_source=dict(file='seen9077.ss',line=variant[3]))
    elif text.startswith('@春原連行＿ドロップキック'):
        emit('portrait_motion',motion='dropkick',duration_ms=280,gan='SSHREN00',gan_set=7,
             macro_source=dict(file='seen9077.ss',line=237))
        emit('shake',pattern=4)
        emit('message_gate')
    elif m:=re.fullmatch(r'@CLRMSGWAIT\((\d+)\)',text):
        emit('clear_message');emit('wait',duration_ms=int(m[1]),interruptible=False)
    elif text in ['@KOEWAITKEY', '@KOEWAIT']:
        from compile_chapters import BASE
        emit('voice_wait',duration_ms=voice_duration(BASE,c.last_voice_id),interruptible=text=='@KOEWAITKEY')
    elif text=='@GCLS(0,255,255,255)':c.scene(scene,line,0,resource='SIRO')
    elif m:=re.fullmatch(r'@BOXFLUSH\((\d+),(\d+),(\d+),(\d+)\)',text):
        emit('flash',color=list(map(int,m.groups()[:3])),duration_ms=int(m[4]))
        emit('wait',duration_ms=int(m[4]),interruptible=True)
    elif text.startswith('@智代コンボ') and re.fullmatch(r'@[^()=]+(?:\(.*\))?',text):
        from chapter_combo import expand
        expand(c,scene,line,text)
    else:return False
    return True


def special_performances(c):
    """Expand the two requested seen0001 entrypoints; keep their real dialogue."""
    from compile_chapters import tokens
    scene='seen0001'
    for entry,start,end in [(1,38,143),(3,239,275),(4,281,375)]:
        c.labels[(scene,f'#Z{entry:02d}')]=len(c.steps)
        source=tokens(scene,start,end)
        don_lines=[n for n,t in source if '@PCMPLAY(don,' in t]
        for line,text in source:
            if 'create(CGSH30,' in text:c.scene(scene,line,0,portraits=['CGSH30'],resource='CURRENT',close=False)
            if 'create(CGSH23B,' in text:c.scene(scene,line,0,portraits=['CGSH23B'],resource='CURRENT',close=False)
            if re.search(r'@mes\(|@KOE\(|@BC00\(',text):c.statement(scene,line,text)
            if entry==1 and '@mes(16000040,' in text:
                c.emit('portrait_motion',scene,line,motion='lower',duration_ms=243)
                c.emit('wait',scene,line,duration_ms=743,interruptible=True)
            if entry==1 and '@mes(16000070,' in text:
                c.emit('portrait_motion',scene,line,motion='giant_swing',duration_ms=800)
                c.emit('sound',scene,line,resource='SWING',channel=0)
                c.emit('message_gate',scene,line)
            if entry in [3,4] and '@PCMPLAY(kick' in text:
                duration=1000 if entry==3 else 2700
                c.emit('portrait_motion',scene,line,motion='fly' if entry==3 else 'bounce',duration_ms=duration)
                c.emit('sound',scene,line,resource='KICK',channel=0)
                if entry==4:
                    for i,delay in enumerate([700,600,500,400,300,200]):
                        if i<5:c.emit('sound',scene,don_lines[i],resource='DON',channel=i+1)
                        c.emit('wait',scene,line,duration_ms=delay,interruptible=False)
                else:c.emit('wait',scene,line,duration_ms=duration,interruptible=True)
        c.emit('portrait_motion',scene,end,motion='reset',duration_ms=0)
        c.scene(scene,end,20,portraits=[],close=False)
        c.emit('return',scene,end)
