"""The complete April12 After Story day, before the original April13 heading."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-07';TITLE='After Story · 4月12日';REVIEW_GROUP=37
RANGES={'seen6800':(1227,1257)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='320c1a3c2a57ba6f'
SPEC=dict(epoch='after07',previous_epoch='after06',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0412',next_jump='seen6800:0413',previous_boundary='after-story.19004250',first_message='after-story.19004270',last_message='after-story.19004300',calendar='B0412',order=42,message_count=4,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the complete April12 day, stopping before the original April13 heading. All artwork reused from existing canonical files.')
def build_chapter(compiler):return build_day(compiler,SPEC)
