"""The complete April7 After Story day, before April8."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-04';TITLE='After Story · 4月7日';REVIEW_GROUP=37
RANGES={'seen6800':(814,895)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='f0abffd0fb3f104b'
SPEC=dict(epoch='after04',previous_epoch='after03',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0407',next_jump='seen6800:0408',previous_boundary='after-story.19002840',first_message='after-story.19002860',last_message='after-story.19003100',calendar='B0407',order=39,message_count=25,profiles='assets/direction/after02-review-profiles.json',scope='Complete school routes; After Story through the complete April7 day, stopping before April8.')
def build_chapter(compiler):return build_day(compiler,SPEC)
