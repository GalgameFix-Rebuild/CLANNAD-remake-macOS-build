"""Original source-gated Akio route opening and complete first bakery day."""
from export_timeline import BASE
from after_followup import build_chapter as build_day
CHAPTER_KEY='after-84';TITLE='After Story · 为秋生守店';REVIEW_GROUP=37
RANGES={'seen7200':(1,1050)};NEW_SCENES=[]
PREVIOUS_FINGERPRINT='c47686543c32c01a'
SPEC=dict(epoch='after84',previous_epoch='after83',chapter_key=CHAPTER_KEY,title=TITLE,ranges=RANGES,previous_fingerprint=PREVIOUS_FINGERPRINT,previous_jump='seen7200',next_jump='seen7200:after-first-bakery-day',previous_boundary='after-story.19039570',first_message='akio-after.12000020',last_message='akio-after.12004430',calendar=None,order=119,message_count=435,profiles='assets/direction/after83-completion-profiles.json',conditional_fixtures='assets/direction/after84-conditional-fixtures.json',scope='Original source-gated Akio route seen7200#Z00:1–1050 only. Enter through the existing original seen6800 JUMP(seen7200) after bakery-help choice/light>10,using24 actual persisted progress states recovered from136 real parenting completions,not synthetic light13 or a linear extension of fantasy ending. Preserve all435originalmessages and162activevoices,first bakery tea/departure,whole first Saturday baking/shop duties,Sanae/Nagisa conversation,park,evening and both authored first-night choices through black4430. Stopbefore1051nextmorning. All24 recovered school histories register0;three original register1 recollections covered by one separately declared historical predicate fixture without normal progress,while shared432routes retain genuine initial flags. Add explicit akio-after namespace rather than a false school date. Four required source-different art resources BG001A/CGAK14BT/19BT/20BT;all other unchanged art/music reused directly after source/catalog AND builtin mapping checks,no PNGcopies. Preserve full source expressions,costumes,adult framing,original light/shadow combinations,black fades and waits. No invented bakery/park/bath/bedroom wholeCG or props from narration. Keep parenting fantasy ending closed for first play and actual prior lightcounts/clear flags;no new reward in this opening. New content/media and necessary old gated/live/Finished/callee/reward/bad saves/history/navigation only,no whole historical sweep.')
def build_chapter(compiler):
 story,score,links=build_day(compiler,SPEC)
 exclusive={'akio-after.12001210','akio-after.12001220','akio-after.12001230'}
 for n in story['nodes'][100068:]:
  initial=score['review_routes'][n['id']]['initial_flags']
  assert initial.get('@@２７日早苗さんとレジ打った',0)==int(n['id']in exclusive)
 score['coverage']['after84_incremental'].update(actual_parenting_completion_profiles=24,original_school_profiles=11,genuine_shared_messages=432,isolated_historical_predicate_exclusive_messages=3,parenting_ending_not_linearly_extended=True)
 return story,score,links
