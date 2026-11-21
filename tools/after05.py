"""The complete April8 After Story day, before the original April10 heading."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-05';TITLE='After Story · 4月8日';REVIEW_GROUP=37
RANGES={'seen6800':(896,994)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='11fc1ee8ba47d14a'
SPEC=dict(epoch='after05',previous_epoch='after04',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0408',next_jump='seen6800:0410',previous_boundary='after-story.19003100',first_message='after-story.19003120',last_message='after-story.19003450',calendar='B0408',order=40,message_count=34,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the complete April8 day, stopping before the original April10 heading. No invented April9 chapter.')
def build_chapter(compiler):return build_day(compiler,SPEC)
