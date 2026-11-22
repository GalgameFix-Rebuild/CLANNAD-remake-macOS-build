"""Complete original rainy Tuesday May11, including the authored engine clock."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-19';TITLE='After Story · 5月11日';REVIEW_GROUP=37
RANGES={'seen6800':(6266,6464)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='10192f75477791cb'
SPEC=dict(epoch='after19',previous_epoch='after18',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0511',next_jump='seen6800:0512',previous_boundary='after-story.19022840',first_message='after-story.19022860',last_message='after-story.19023490',calendar='B0511',order=54,message_count=64,profiles='assets/direction/after11-review-profiles.json',resumable_pcm=['ENGINE'],scope='Complete school routes; After Story through the complete original rainy Tuesday May11 workday and evening conversation, stopping before May12. Original nonlooping engine, cloudy/rainy backgrounds and Tuesday calendar vignette retained; all characters reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
