"""Faithful seen9081#Z03 expansion, including original key/clock skip predicate."""
def expand(c, scene, line):
 def emit(kind, at, **kw):return c.emit(kind, scene, line, macro_source=dict(file='seen9081.ss',line=at), **kw)
 def wait(ms, at, key=False):emit('wait',at,duration_ms=ms,interruptible=key)
 def caption(index,resource,at,reveal):emit('graphic_caption',at,index=index,resource=resource,x=640,y=480,duration_ms=reveal,replace=False)
 def clear(index,ms,at):emit('caption_clear',at,index=index,duration_ms=ms)
 emit('movie',106,show=True,resource='SZZC',duration_ms=240000)
 emit('clock_start',109,index=0)
 wait(155900,111,True)
 # A click always ends the key wait; only a previously saved Nagisa plus
 # an actually early click bypasses the captions. Natural expiry shows them.
 flag=emit('branch',113,left=dict(variable='@渚は助けた'),op='==',right=dict(literal=1),false_target=0)
 early=emit('clock_branch',113,index=0,before_ms=155900,target=0)
 flag['false_target']=len(c.steps)
 caption(1,'SZZD00',117,2750);wait(5700,120)
 clear(1,2250,122);wait(2250,124)
 caption(2,'SZZD10',126,4050);wait(7500,129)
 clear(2,2250,131);wait(5250,133)
 # Source fade/hold/clear durations; split cuts3/4 and6/7 occupy the left
 # and right portions of one line, rather than overlaying centered strings.
 for cut,show,reveal_wait,hold_line,clear_line,clear_wait,tail_line,hold in [(0,138,140,142,144,146,148,2290),(1,153,155,157,159,161,163,2390),(2,167,169,171,173,175,177,2390)]:
  caption(3,f'SZZD20_{cut}',show,990);wait(990,reveal_wait);wait(hold,hold_line);clear(3,1320,clear_line);wait(1320,clear_wait);wait(2020,tail_line)
 caption(3,'SZZD20_3',181,990);wait(990,183);wait(2390,185)
 caption(4,'SZZD20_4',190,990);wait(990,192);wait(2790,194)
 clear(3,1320,196);clear(4,1320,197);wait(1320,199);wait(2420,201)
 caption(3,'SZZD20_5',205,990);wait(990,207);wait(2390,209);clear(3,1320,211);wait(1320,213);wait(2020,215)
 caption(3,'SZZD20_6',219,990);wait(990,221);wait(2390,223)
 caption(4,'SZZD20_7',227,990);wait(990,229);wait(3990,231)
 clear(3,1320,233);clear(4,1320,234);wait(1320,236);wait(3820,238)
 early['target']=len(c.steps)
 emit('clock_reset',242,index=0)
 c.scene(scene,line,0,resource='SIRO',close=True,update_background=True)
 c.steps[-1]['macro_source']=dict(file='seen9081.ss',line=243)
 c.steps[-1].update(duration_ms=0,interruptible=False,transition_source=dict(file='seen9081.ss',line=243))
 emit('movie_fade_to_white',244,duration_ms=2400);wait(2400,245)
 emit('caption_clear',253,duration_ms=0)
 emit('movie',256,show=False,resource='SZZC',duration_ms=240000)
