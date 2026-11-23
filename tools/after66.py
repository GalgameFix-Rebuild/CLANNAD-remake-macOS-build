"""Original holding-on conversation, conditional voices and white farewell."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-66';TITLE='After Story · 不愿松开的手';REVIEW_GROUP=37
RANGES={'seen6801':(4944,5054)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='1ced1bf0ea10ef35'
SPEC=dict(epoch='after66',previous_epoch='after65',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6801:after-first-cry',next_jump='seen6801:after-holding-on',previous_boundary='after-story.19102800',first_message='after-story.19102820',last_message='after-story.19103550',calendar=None,order=101,message_count=74,profiles='assets/direction/after44-review-profiles.json',conditional_fixtures='assets/direction/after66-conditional-fixtures.json',scope='Original full holding-on/family-future conversation through final repeated name, original 1000ms dialogue close,500ms hold and5000ms white transition. Original IF light<13 controls first six messages;68 genuine current paths retain7/8/9 lights and cover all74 nodes. Future13-light false branch compiled/tested through an isolated predicate fixture and local review snapshot; all production profiles/player progress remain unchanged and inspection routes are copied from a genuine-only compilation. Two raw bedside CG expressions FGNG15B closed-eye tiny open smile and FGNG15D closed-eye tiny closed smile; FGNG15C/E reused directly, adult Nagisa/Tomoya hand only, no baby/new props in source CG. Preserve WINDOW_CLOSE_OFF on B/D/E, normal tone0, active680115520/540 and muted680115560 exclusion. Source black/white graphics reused, no extra music/SFX or date. Stop before IF light==13/JUMP6803 at5055; only new content/media and affected first-cry saves/history/navigation checked.')
def build_chapter(compiler):
 normal=dict(SPEC);normal.pop('conditional_fixtures');_,genuine_score,_=build_day(compiler,normal)
 story,score,links=build_day(type(compiler)(),SPEC)
 # Future predicate coverage may add an edge, never an inspection progress seed.
 assert set(score['review_routes'])==set(genuine_score['review_routes'])
 score['review_routes']=genuine_score['review_routes']
 score['coverage']['after66_incremental']['inspection_routes_genuine_only']=True
 return story,score,links
