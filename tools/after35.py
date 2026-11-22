"""Original undated visit to Tomoya's father and both conversations around it."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-35';TITLE='After Story · 拜访父亲';REVIEW_GROUP=37
RANGES={'seen6800':(10819,12066)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='08aa91b0e1b89b97'
SPEC=dict(epoch='after35',previous_epoch='after34',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:after-june-stories',next_jump='seen6800:after-father-visit',previous_boundary='after-story.19039960',first_message='after-story.19039970',last_message='after-story.19045490',calendar=None,boundary_labels={'seen6800':['#NATU']},order=70,message_count=542,profiles='assets/direction/after34-review-profiles.json',scope='Original undated dinner, next-day visit to Tomoya’s father, both authored choices and complete return-home conversation; stop before the following mid-July summer heading at19045500. Genuine existing school profiles only. New and affected content/media checked; prior chapter records reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
