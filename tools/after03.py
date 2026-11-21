"""The complete April6 After Story day, before April7."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-03';TITLE='After Story · 4月6日';REVIEW_GROUP=37
RANGES={'seen6800':(724,813)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='593896ec016f9221'
SPEC=dict(epoch='after03',previous_epoch='after02',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0406',next_jump='seen6800:0407',previous_boundary='after-story.19002530',first_message='after-story.19002550',last_message='after-story.19002840',calendar='B0406',order=38,message_count=30,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the complete April6 day, stopping before April7.')
def build_chapter(compiler):return build_day(compiler,SPEC)
