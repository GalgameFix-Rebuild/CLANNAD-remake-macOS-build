"""Complete original Saturday May8 workday; all art is already canonical."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-16';TITLE='After Story · 5月8日';REVIEW_GROUP=37
RANGES={'seen6800':(4879,5096)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='4480df88309122bc'
SPEC=dict(epoch='after16',previous_epoch='after15',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0508',next_jump='seen6800:0509',previous_boundary='after-story.19017830',first_message='after-story.19017850',last_message='after-story.19018610',calendar='B0508',order=51,message_count=77,profiles='assets/direction/after11-review-profiles.json',scope='Complete school routes; After Story through the complete original Saturday May8 workday and evening, stopping before May9. All art and the Saturday calendar vignette read existing canonical files; no duplicated PNGs.')
def build_chapter(compiler):return build_day(compiler,SPEC)
