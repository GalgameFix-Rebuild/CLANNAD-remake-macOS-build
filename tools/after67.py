"""Original dream of the school hill, full farewell and white close."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-67';TITLE='After Story · 不再后悔的相遇';REVIEW_GROUP=37
RANGES={'seen6801':(5055,5210)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='5a412bfe9c241b0d'
SPEC=dict(epoch='after67',previous_epoch='after66',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6801:after-holding-on',next_jump='seen6801:after-hill-farewell',previous_boundary='after-story.19103550',first_message='after-story.19103580',last_message='after-story.19104180',calendar=None,order=102,message_count=61,profiles='assets/direction/after44-review-profiles.json',conditional_fixtures='assets/direction/after67-conditional-fixtures.json',bounded_next_scenes=['seen6803'],scope='Original IF light==13 bounded jump to seen6803 preserved without inventing future ending or awarding progress. Genuine current7/8/9-light paths retain original2000ms wait/white view and complete61-message dream farewell and resolve,18 active original voices; muted680115620/680/760/820/940/980 excluded. Four full opaque CGs FGNG16 rear Nagisa amid pale cherry/blue-white dream light and FGNG17B/A/D frontal open gentle smile/closed smiling eyes/tiny hesitant mouth; school-memory identity, uniform, original arm/body pose and white field retained. Three WINDOW_CLOSE_OFF switches preserve dialogue. Final19104180 then original1000ms close,2000ms white transition and1500ms hold; stop before5211 caption/EC sequence. No concrete date, invented choice, new music/effect or extra person/props. Isolated13-light predicate only checks source jump and terminal prior3550; production profiles/progress unchanged and all inspection routes copied from genuine-only compilation. Only new content/media and affected holding-on saves/history/navigation checked.')
def build_chapter(compiler):
 normal=dict(SPEC);normal.pop('conditional_fixtures');_,genuine_score,_=build_day(compiler,normal)
 story,score,links=build_day(type(compiler)(),SPEC)
 assert set(score['review_routes'])==set(genuine_score['review_routes'])
 score['review_routes']=genuine_score['review_routes'];score['coverage']['after67_incremental']['inspection_routes_genuine_only']=True
 return story,score,links
