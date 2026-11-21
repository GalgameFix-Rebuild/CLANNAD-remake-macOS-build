"""The original April13 narration, with no invented calendar or date flags."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-08';TITLE='After Story · 4月13日';REVIEW_GROUP=37
RANGES={'seen6800':(1258,1261)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='d8cacb271f696be1'
SPEC=dict(epoch='after08',previous_epoch='after07',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0413',next_jump='seen6800:0414',previous_boundary='after-story.19004300',first_message='after-story.19004320',last_message='after-story.19004320',calendar=None,order=43,message_count=1,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the original April13 narration, stopping before the April14 date assignments. No calendar, image, voice or date flag invented for this transition.')
def build_chapter(compiler):return build_day(compiler,SPEC)
