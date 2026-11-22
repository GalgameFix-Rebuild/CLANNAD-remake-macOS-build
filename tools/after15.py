"""Complete May7; both May6 day-ending saves continue to the same Friday."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-15';TITLE='After Story · 5月7日';REVIEW_GROUP=37
RANGES={'seen6800':(4549,4878)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='c3981799671a3c7f'
SPEC=dict(epoch='after15',previous_epoch='after14',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0507',next_jump='seen6800:0508',previous_boundary='after-story.19016650',previous_boundaries=['after-story.19016080','after-story.19016650'],first_message='after-story.19016670',last_message='after-story.19017830',calendar='B0507',order=50,message_count=117,profiles='assets/direction/after11-review-profiles.json',scope='Complete school routes; After Story through the complete original May7 workday and evening at home, stopping before May8. Both original May6 day-ending messages continue. Existing canonical art reused wherever identical.')
def build_chapter(compiler):return build_day(compiler,SPEC)
