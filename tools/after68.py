"""Original farewell captions/EC and first years of childrearing."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-68';TITLE='After Story · 流逝的岁月';REVIEW_GROUP=37
RANGES={'seen6801':(5211,5235),'seen6802':(1,181)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='99612d1e4faf4a4a'
SPEC=dict(epoch='after68',previous_epoch='after67',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6801:after-hill-farewell',next_jump='seen6802:after-lost-years',previous_boundary='after-story.19104180',first_message='after-story.19104210',last_message='after-story.19104700',calendar=None,order=103,message_count=49,profiles='assets/direction/after44-review-profiles.json',continuation_scene='seen6802',scope='Original final climbing captions FGMS42/33/34, exact EC sequence/timing/music fade adapted as native text with original GAN reveal/fade times and title identity; no bitmap copies. Continue genuine JUMP seen6802 through opening habit captions FGMS43..49, work/grief/Sanae visits and passing years to first summer19104700; stop before Sunday visit182. Preserve FADE0 black, source BGM01 canonical town.ogg, four active Sanae voices and muted680200000 exclusion, original Ushio window-title metadata, normal tone0 and no invented date/progress. One new BG044D raw same-room D removes two dango only,7 unchanged prior art read directly; all source caption text transcribed from original localized PNGs and source Japanese. No infant/young Ushio image or new alcohol/tobacco props invented from narration. Source future13-light seen6803 exit stays pending/closed; normal profiles unchanged. Only new content/media and affected hill-farewell saves/history/navigation checked.')
def build_chapter(compiler):
 original=compiler.statement
 def statement(scene,line,text):
  if text=='SAVEPOINT':
   compiler.emit('unsupported',scene,line,classification='nonvisual_metadata',command=text,creates_savepoint=True,reason='Original engine savepoint marker; native message snapshots and timed-save restoration preserve this boundary without granting player progress.')
   compiler.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=1));return
  if text!='@子育て編ＥＣ':return original(scene,line,text)
  before=len(compiler.steps)
  # Original _CL_forCLANNAD.inc:1187 -> seen9082:00. Native text
  # recreates the two original title objects without importing logo bitmaps.
  def emit(kind,macro_line,**kw):return compiler.emit(kind,scene,line,macro_source=dict(file='seen9082.ss',line=macro_line),**kw)
  emit('graphic_caption',48,index=12,resource='NAGISA_EC_INTRO',x=640,y=820,duration_ms=0,replace=True)
  emit('wait',55,duration_ms=800,interruptible=True)
  emit('graphic_caption',57,index=12,resource='NAGISA_EC',x=640,y=820,duration_ms=2548,replace=True)
  emit('wait',60,duration_ms=2548,interruptible=False)
  emit('music_fade',63,duration_ms=6000)
  emit('wait',65,duration_ms=4000,interruptible=True)
  emit('caption_clear',67,duration_ms=1620)
  emit('wait',70,duration_ms=1620,interruptible=False)
  emit('wait',72,duration_ms=1000,interruptible=True)
  compiler.scene(scene,line,4,resource='SIRO',close=False,update_background=True);compiler.steps[-1].update(duration_ms=3000,transition_source=dict(file='seen9082.ss',line=79),macro_source=dict(file='seen9082.ss',line=77))
  emit('wait',87,duration_ms=1000,interruptible=True)
  compiler.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=len(compiler.steps)-before))
 compiler.statement=statement
 return build_day(compiler,SPEC)
