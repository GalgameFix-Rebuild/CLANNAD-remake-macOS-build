"""The complete May5 move-in day and its first authored After Story choice."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-13';TITLE='After Story · 5月5日';REVIEW_GROUP=37
RANGES={'seen6800':(3114,3636)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='a9fc632d81f41ddf'
SPEC=dict(epoch='after13',previous_epoch='after12',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0505',next_jump='seen6800:0506',previous_boundary='after-story.19011010',first_message='after-story.19011030',last_message='after-story.19013300',calendar='B0505',order=48,message_count=223,profiles='assets/direction/after11-review-profiles.json',scope='Complete school routes; After Story through the complete original May5 move-in day and both original choices, stopping before May6. Existing canonical art reused wherever identical; original gesture differences retained.')
def build_chapter(compiler):return build_day(compiler,SPEC)
