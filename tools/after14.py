"""Complete May6: the first workday, original nested choices and day exits."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-14';TITLE='After Story · 5月6日';REVIEW_GROUP=37
RANGES={'seen6800':(3637,4548)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='fc289a604948b286'
SPEC=dict(epoch='after14',previous_epoch='after13',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0506',next_jump='seen6800:0507',previous_boundary='after-story.19013300',first_message='after-story.19013320',last_message='after-story.19016650',calendar='B0506',order=49,message_count=317,profiles='assets/direction/after11-review-profiles.json',boundary_labels={'seen6800':['#A0507']},resumable_pcm=['ENGINE'],scope='Complete school routes; After Story through the complete original May6 first workday and all nested choices and authored day exits, stopping before May7. Existing canonical art reused; genuine scene lighting differences retained.')
def build_chapter(compiler):return build_day(compiler,SPEC)
