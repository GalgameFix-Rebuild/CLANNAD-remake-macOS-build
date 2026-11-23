"""Original travel eve and full first day alone with Ushio."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-70';TITLE='After Story · 与汐独处的一天';REVIEW_GROUP=37
RANGES={'seen6802':(459,1185)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='c0ad3eceea716481'
SPEC=dict(epoch='after70',previous_epoch='after69',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6802:after-summer-invitation',next_jump='seen6802:after-first-day-with-ushio',previous_boundary='after-story.19105820',first_message='after-story.19105830',last_message='after-story.19109530',calendar=None,order=105,message_count=371,profiles='assets/direction/after44-review-profiles.json',scope='Original travel-eve preparation and full first holiday day alone with Ushio: empty bakery and Sanae letter, backpack/hat waiting, parent-child awkwardness, broken turtle toy and unsuccessful repair, summer food errand and full lunch, night dinner/waiting and lights-out sleep. Stop before next morning1186, next19109540. Preserve source G1600 name-known macro, all57 active voices, BGM15/08A/08D/08C/21 source switches/fades, two KEIKA passages and final BG102N2 lights-off night without added fade. Four new original background variants and eleven original five-year-old Ushio expression/costume variants, H/R are source hat/backpack details not zoom. Keep child-sized source vertical placement, bob/hair ribbons, navy sailor outfit/white-blue collar/tie and source tiny expressions, original backpack/hat straps and neutral diffuse lighting. Five prior art resources directly reused. No invented letter/bag closeup, visible baby, turtle/food CG, dropped-child injury CG, smoking hands, bicycle woman portrait or extra SFX absent from source. Incremental new content/media and affected invitation saves/history/navigation only; no invented calendar or normal progress grant by review.')
def build_chapter(compiler):
 original=compiler.statement
 def statement(scene,line,text):
  if text!='@@汐の名前判明':return original(scene,line,text)
  compiler.emit('assign',scene,line,variable='G[1600]',value=dict(literal=1),command=text,macro_source=dict(file='_CL_forCLANNAD.inc',line=336))
  compiler.coverage.append(dict(source=dict(file=scene+'.ss',line=line),emitted_steps=1))
 compiler.statement=statement
 return build_day(compiler,SPEC)
