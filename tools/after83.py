"""Complete original fantasy XII call, farewell performance and parenting clear."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
import re
CHAPTER_KEY='after-83';TITLE='After Story · 幻想世界的告别';REVIEW_GROUP=37
RANGES={'seen6802':(8120,8131),'seen6900':(1379,1651)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='a8bb2948533b0a84'
SPEC=dict(epoch='after83',previous_epoch='after82',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6802:after-winter-journey',next_jump='seen6802:after-fantasy-farewell',previous_boundary='after-story.19138580',first_message='fantasy.01008300',last_message='fantasy.01010260',calendar=None,order=118,message_count=197,profiles='assets/direction/after44-review-profiles.json',scope='Complete original seen6802:8120–8131 and actual FARCALL seen6900#Z12:1379–1651,return,parenting-clear assignment,2000mswait and original title exit. Preserve all197originalmessages,fantasyXII whiteEC/window,BG300snow, inheritedBGM26A and its5000ms150/255->255/255 channel-volume envelopes,DANGO looping PCM channel15 at180/255 with5000msfade,stop100/reset255. Recreate original SPAPA00/10 localized farewell/papa words as native glyphs with original GAN delays1320/2400/4010/2600/2700,including1700ms second-caption delay and independent first2250msclear. No invented child/robotCG or voice. Preserve complete source waits,cursoroff,normalwindowreturn,musicfade7000,and set parentingclear only after actual callee return;no light or duplicate reward. Existing opening-v3/snow.png BG300 and music directly reused,no new PNGs or copies. Check new source/media,real progress completion/replay,old timedoutro/Finished/live/callee/reward/bad saves and affected navigation/history only. Future13light birth remains source-gated;do not append it linearly to first-play parenting ending.')
def build_chapter(compiler):
 original=compiler.statement
 def statement(scene,line,text):
  before=len(compiler.steps)
  def emit(kind,macro_line=None,**kw):
   if macro_line is not None:kw['macro_source']=dict(file='seen9083.ss',line=macro_line)
   return compiler.emit(kind,scene,line,**kw)
  if m:=re.fullmatch(r'@MVOLSET\((\d+),(\d+)\)',text):emit('music_volume',volume=int(m[1]),duration_ms=int(m[2]))
  elif m:=re.fullmatch(r'@PCMVOLSET\((\d+),(\d+)\)',text):emit('ambient_volume',channel=int(m[1]),volume=int(m[2]))
  elif text=='@パパっ':
   emit('graphic_caption',53,index=14,resource='SPAPA00',x=640,y=480,duration_ms=1320,replace=True)
   emit('wait',56,duration_ms=1320,interruptible=True)
   emit('wait',58,duration_ms=2400,interruptible=True)
   emit('caption_clear',60,index=14,duration_ms=2250)
   emit('graphic_caption',61,index=15,resource='SPAPA10',x=640,y=480,duration_ms=4010,replace=False)
   emit('wait',64,duration_ms=4010,interruptible=True)
   emit('wait',66,duration_ms=2600,interruptible=True)
   emit('caption_clear',68,index=15,duration_ms=2700)
   emit('wait',69,duration_ms=2700,interruptible=True)
  else:return original(scene,line,text)
  compiler.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=len(compiler.steps)-before))
 compiler.statement=statement
 return build_day(compiler,SPEC)
