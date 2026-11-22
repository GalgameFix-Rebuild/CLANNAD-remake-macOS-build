"""Complete original Friday May14 emergency overtime and the call home."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-22';TITLE='After Story · 5月14日';REVIEW_GROUP=37
RANGES={'seen6800':(7230,7433)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='875a928c3eb619e8'
SPEC=dict(epoch='after22',previous_epoch='after21',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:0514',next_jump='seen6800:0515',previous_boundary='after-story.19026510',first_message='after-story.19026530',last_message='after-story.19027270',calendar='B0514',order=57,message_count=75,profiles='assets/direction/after11-review-profiles.json',resumable_pcm=['ENGINE'],scope='Complete school routes; After Story through the complete original Friday May14 emergency overtime, call home and air-conditioner installation, stopping before May15. Original black narration, sunset tones and nonlooping engine retained; two sunset backgrounds added and all characters reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
