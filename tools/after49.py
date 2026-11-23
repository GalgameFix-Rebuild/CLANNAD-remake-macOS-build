"""Original town road development, school rebuilding and nighttime reflection."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-49';TITLE='After Story · 变迁中的小镇';REVIEW_GROUP=37
RANGES={'seen6800':(21682,21947)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='020638005e99ceb2'
SPEC=dict(epoch='after49',previous_epoch='after48',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:after-restaurant-visit',next_jump='seen6800:after-changing-town',previous_boundary='after-story.19082600',first_message='after-story.19082610',last_message='after-story.19083690',calendar=None,order=84,message_count=109,profiles='assets/direction/after44-review-profiles.json',scope='Original newspaper report with Yoshino, road development and work, evening discussion of old school demolition, apologies and fear of change, complete nighttime conversation and memory reflection. Preserve the first Yoshino voice on black before the office appears, source scene changes and final black fade. Stop before next morning19083700. Reuse eleven genuine profiles and all actual prior choices without synthetic flags or future progress; all17 existing art resources reused directly including builtinBG011. Incremental content/audio and affected save/history/navigation only; historical media evidence reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
