"""The undated Nagisa-later farewell, before the original work introduction."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-10';TITLE='After Story · 渚·后日';REVIEW_GROUP=37
RANGES={'seen6800':(1358,1433)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='e6be1b840981d242'
SPEC=dict(epoch='after10',previous_epoch='after09',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:nagisa-later',next_jump='seen6800:work-introduction',previous_boundary='after-story.19004630',first_message='after-story.19004650',last_message='after-story.19004880',calendar=None,order=45,message_count=24,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the undated Nagisa-later farewell and wish for independence, stopping before the original work-introduction heading. Date display remains disabled exactly as authored; no invented date or artwork.')
def build_chapter(compiler):return build_day(compiler,SPEC)
