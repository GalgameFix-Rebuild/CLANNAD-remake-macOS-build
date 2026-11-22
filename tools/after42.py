"""Original New Year family visit, both authored menus and Nagisa conversations."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-42';TITLE='After Story · 新年的家人';REVIEW_GROUP=37
RANGES={'seen6800':(16127,17197)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='9b79eda53994511b'
SPEC=dict(epoch='after42',previous_epoch='after41',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6800:after-autumn-winter',next_jump='seen6800:after-new-year',previous_boundary='after-story.19061260',first_message='after-story.19061270',last_message='after-story.19064920',calendar=None,order=77,message_count=355,profiles='assets/direction/after34-review-profiles.json',scope='Original New Year visit at Furukawa home, Akio/Sanae family conversations, both original menus and full Nagisa follow-up conversations. Preserve all authored alternatives and original winter clothing/rooms. Continue prior autumn/winter montage and stop before the renewed winter illness at19064930. Reuse genuine authored prior menu choices, without synthetic flags or future progress. Incremental new content/media and directly affected save/history/navigation interfaces only; prior evidence reused.')
def build_chapter(compiler):return build_day(compiler,SPEC)
