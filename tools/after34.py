"""Original undated June transition with conditional Sanae and Yoshino stories."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-34';TITLE='After Story · 六月的故事';REVIEW_GROUP=37
RANGES={'seen6800':(10735,10818),'seen7000':(1,2103),'seen7100':(1605,4478)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='57473853a76c5354'
SPEC=dict(epoch='after34',previous_epoch='after33',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:after-father-stage',next_jump='seen6800:after-june-stories',previous_boundary='after-story.19039750',previous_boundaries=['after-story.19038770','after-story.19039750'],first_message='sanae.13000010',last_message='after-story.19039960',calendar=None,order=69,message_count=1889,profiles='assets/direction/after34-review-profiles.json',resumable_pcm=['ENGINE'],conditional_fixtures='assets/direction/after34-conditional-fixtures.json',scope='Complete school routes; original undated June transition, conditional Sanae story and Yoshino entry02, stopping before the following dinner at19039970. Preserve original light gains, caller conditions, all choices, RETURN and subsequent June continuations. New and affected media only; prior chapter records reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
