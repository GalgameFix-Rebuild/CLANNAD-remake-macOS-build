"""Original complete epilogue and final voiced caption sequence."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-90';TITLE='After Story · 尾声';REVIEW_GROUP=37
RANGES={'seen6803':(668,1283)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='dc45a840d30d6a3d'
SPEC=dict(epoch='after90',previous_epoch='after89',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6803:#Z04',next_jump='seen6803:true-ending-complete',previous_boundary='after-story.19140470',first_message='after-story.19140520',last_message='after-story.19141800',calendar=None,order=125,message_count=129,profiles='assets/direction/after89-completion-profiles.json',conditional_fixtures='assets/direction/after90-conditional-fixtures.json',resumable_pcm=['SIZEN'],extra_inputs=['assets/story/native-captions.json'],finished_conditions={'after-story.19140470':dict(variable='@子育て編で風子来訪',equals=1)},scope='Complete original seen6803#Z04:668–1283:129original epilogue messages,Kouko/Fuko banter,hospital visit and reunion scent,seven original voiced white-on-black final captions with source nature loop/fade and source waits,final white and original true-end assignment/title exit. Two actual prior13/rescue/truecredits profiles without future flags injected. No-Fuko closed title preserved both in source control flow and conditional Finished save upgrades;seven final captions use original localized text table20 IDs2480–2540,not new dialogue nodes or PNGcopies. One required original Kouko15 sprite;all unchanged art/audio reused directly. Source final completion only after the entire spoken coda;no new light. Incremental content/media plus affected earlier Finished/Time/live/history/navigation only.')
def build_chapter(compiler):
 original=compiler.statement
 def statement(scene,line,text):
  original(scene,line,text)
  if scene=='seen6803' and line>=1216 and text.startswith('@KOE2('):
   assert compiler.steps[-1]['kind']=='voice'
   compiler.steps[-1]['caption_voice']=True
 compiler.statement=statement
 return build_day(compiler,SPEC)
