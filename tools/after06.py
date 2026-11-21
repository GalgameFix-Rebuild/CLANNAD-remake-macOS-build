"""The complete April10 After Story day, before the original April12 heading."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-06';TITLE='After Story · 4月10日';REVIEW_GROUP=37
RANGES={'seen6800':(995,1226)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='962aa8f16819e43b'
SPEC=dict(epoch='after06',previous_epoch='after05',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0410',next_jump='seen6800:0412',previous_boundary='after-story.19003450',first_message='after-story.19003470',last_message='after-story.19004250',calendar='B0410',order=41,message_count=79,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the complete April10 day, stopping before the original April12 heading. No invented April9 or April11 chapters.')
def build_chapter(compiler):return build_day(compiler,SPEC)
