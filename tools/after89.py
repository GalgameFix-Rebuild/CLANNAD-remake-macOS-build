"""The source final-song coda and genuine true-ending credits."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
import hashlib
CHAPTER_KEY='after-89';TITLE='After Story · 献给小镇的歌';REVIEW_GROUP=37
RANGES={'seen6803':(624,667)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='315fe0f1a4ba5678'
SPEC=dict(epoch='after89',previous_epoch='after88',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6803:#Z03',next_jump='seen6803:#Z04',previous_boundary='after-story.19140430',first_message='after-story.19140440',last_message='after-story.19140470',calendar=None,order=124,message_count=4,profiles='assets/direction/after88-completion-profiles.json',conditional_fixtures='assets/direction/after89-conditional-fixtures.json',extra_inputs=['tools/chapter_true_credits.py','reference/original/scripts/source/seen9999.ss'],scope='Original seen6803#Z03:624–667 only:four final-song messages,FGNG20 family closeup and genuine seen9999#Z01 true-ending credits. Original BGM34 one-shot,25000ms opening whitefade,29photo phases,five main staff cards,three scrolling strips,natural284000ms,prior-earned truecredits flag required for early skip after25seconds;skip7500ms,normal302000ms post-last. Only truecredits-seen flag earned after return;no light or final-epilogue flag granted. Two actual13/rescue1 parents;isolated no-Fuko predicate fixture covers original closed title without granting normal progress. Nine raw new CGs,15existing CGs directly reused through runtime-only numeric source vignette masks;no PNGcopies. Stop before#Z04 epilogue. Incremental new media and affected saves/navigation only.')
def build_chapter(compiler):
 story,score,links=build_day(compiler,SPEC)
 if not any(r['file']=='seen9999.ss'for r in score['sources']):score['sources'].append(dict(file='seen9999.ss',sha256=hashlib.sha256((BASE/'reference/original/scripts/source/seen9999.ss').read_bytes()).hexdigest()))
 return story,score,links
