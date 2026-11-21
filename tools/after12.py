"""The original undated next-day talk with Akio, before the May5 calendar."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-12';TITLE='After Story · 翌日的坦白';REVIEW_GROUP=37
RANGES={'seen6800':(2517,3113)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='968d84c6dff4aaaf'
SPEC=dict(epoch='after12',previous_epoch='after11',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:work-next-day',next_jump='seen6800:0505',previous_boundary='after-story.19009060',first_message='after-story.19009070',last_message='after-story.19011010',calendar=None,order=47,message_count=195,profiles='assets/direction/after11-review-profiles.json',scope='Complete school routes; After Story through the original undated next-day discussion with Akio, stopping before the May5 heading. Date display remains disabled; all art reused from existing canonical files.')
def build_chapter(compiler):return build_day(compiler,SPEC)
