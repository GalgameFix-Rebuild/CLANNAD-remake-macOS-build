"""Complete original Monday May10, continuing either Sunday ending."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-18';TITLE='After Story · 5月10日';REVIEW_GROUP=37
RANGES={'seen6800':(6215,6265)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='e4e7e29d3a3a7eef'
SPEC=dict(epoch='after18',previous_epoch='after17',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0510',next_jump='seen6800:0511',previous_boundary='after-story.19022720',previous_boundaries=['after-story.19022280','after-story.19022720'],first_message='after-story.19022740',last_message='after-story.19022840',calendar='B0510',order=53,message_count=11,profiles='assets/direction/after11-review-profiles.json',scope='Complete school routes; After Story through the complete original Monday May10 return to work and invoice lesson, stopping before May11. Both Sunday endings continue; all art reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
