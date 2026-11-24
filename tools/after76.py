"""Original optional Kouko/Fuko reunion and common father-daughter park days."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-76';TITLE='After Story · 公园里的重逢';REVIEW_GROUP=37
RANGES={'seen6802':(4370,5695)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='db098797a213ede5'
SPEC=dict(epoch='after76',previous_epoch='after75',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen6802:after-new-father-daughter-life',next_jump='seen6802:after-park-reunion',previous_boundary='after-story.19124160',first_message='after-story.19124190',last_message='after-story.19128660',calendar=None,order=111,message_count=426,profiles='assets/direction/after44-review-profiles.json',conditional_fixtures='assets/direction/after76-conditional-fixtures.json',scope='Complete original optional Kouko/Fuko park encounter and common father-daughter park conversation:425 regular original messages plus one combined parallel-message node retaining both source text19128310/19128320. Begin4370 including original spent-Fuko-light predicate,skip assignment and GOTO#KOUEN;keep visit-versus-wait choice and complete authored histories/address forms,Yoshino/Kouko wedding announcement,Fuko awakening reunion,original once-only recovered Fuko light,and common Ushio park/swing conversation through28660 with original3000ms music fade. End5695 BEFORE5696 unseen-event predicate;next chapter must include that predicate and #AKI skip,not start directly at wedding. All11 genuine profiles have spent-Fuko-light1. One declared isolated0 fixture preserves the original entry skip edge without adding messages or granting normal progress;all426 nodes have genuine routes,which remain preferred for inspection. Preserve all original choices/flags and genuine inherited Naoyuki clear/light/name states. Character rules follow actual Fuko/Yoshino across sprites/background/wholeCG;new Fuko casual C expressions/gestures and distinct turned-head30–33 expressions(not chibi/comedy inferred from suffixes) inspected individually from originals,not forced into uniform or fixed existing drawing template. Child Ushio original A wardrobe/expressions/heights retained. Reuse unchanged backgrounds/Kouko/Yoshino/Akio/Sanae and original music/SFX directly. No invented wedding/headpat/swing/singing CG or additional singing track;this chapter stops before wedding scene. Incremental new content/media and affected previous kindergarten/call-return/summer-ending saves/history/navigation only.')
def build_chapter(compiler):
 story,score,links=build_day(compiler,SPEC)
 # Keep the isolated entry-skip edge,while inspection of shared nodes uses real progress.
 genuine=dict(SPEC);genuine.pop('conditional_fixtures')
 original_story,original_score,_=build_day(type(compiler)(),genuine)
 new_ids={n['id']for n in story['nodes'][98374:]}
 assert len(new_ids)==426 and new_ids<={n['id']for n in original_story['nodes']}
 for id in new_ids:score['review_routes'][id]=original_score['review_routes'][id]
 score['coverage']['after76_incremental'].update(genuine_routes_preferred=True,isolated_skip_exclusive_messages=0)
 return story,score,links
