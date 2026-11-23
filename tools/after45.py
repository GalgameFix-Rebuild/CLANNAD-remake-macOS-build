"""Original father meeting, departure and marriage registration."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-45';TITLE='After Story · 成为家人';REVIEW_GROUP=37
RANGES={'seen6800':(18432,18558)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='15b6472dae9bb252'
SPEC=dict(epoch='after45',previous_epoch='after44',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:after-graduation',next_jump='seen6800:after-marriage-registration',previous_boundary='after-story.19069990',first_message='after-story.19070000',last_message='after-story.19070500',calendar=None,order=80,message_count=51,profiles='assets/direction/after44-review-profiles.json',scope='Original later visit to Tomoya father, Nagisa greeting her father-in-law, complete departure conversation and marriage registration with her new name. Preserve original empty partition view without inventing a father portrait, original voices and spring exterior. Continue previous live graduation saves through the full hand-holding CG tail; finished graduation saves resume after it. Stop before newlywed home dialogue19070510. Reuse eleven genuine profiles and original prefix choices without synthetic flags or future progress. Incremental new content/media and affected save/history/navigation only; historical evidence reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
