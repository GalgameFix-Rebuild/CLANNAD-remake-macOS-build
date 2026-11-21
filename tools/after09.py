"""The original April14 deadline and family support, without a calendar call."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-09';TITLE='After Story · 4月14日';REVIEW_GROUP=37
RANGES={'seen6800':(1262,1357)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='a5bcbc1dc4e5489b'
SPEC=dict(epoch='after09',previous_epoch='after08',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0414',next_jump='seen6800:nagisa-later',previous_boundary='after-story.19004320',first_message='after-story.19004340',last_message='after-story.19004630',calendar=None,order=44,message_count=30,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the original April14 deadline and its family-support narration, stopping before the undated Nagisa-later heading. No invented calendar animation or new artwork.')
def build_chapter(compiler):return build_day(compiler,SPEC)
