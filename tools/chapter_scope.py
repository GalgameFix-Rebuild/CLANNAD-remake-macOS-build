"""Dormant original text outside the current official-name April 14–26 scope.

seen5421 also serves April 22; those conditional messages return automatically
when that day is compiled. The official edition fixes 岡崎朋也, so custom-name
jokes are dormant. Unknown unreachable messages still fail compilation.
"""

EXCLUSIONS = {
    'seen6502': {18121040,18121050}, # Custom surname 歌丸; official protagonist is 岡崎朋也.
    'seen5428': {8027670}, # Surname-only joke requires the custom surname 蛭子.
    'seen5418': {8001040,8001120},
    'seen6416': {18003840, 18003970, 18004100, 18003850, 18003980, 18004110, 18003860, 18003990, 18004120, 18003870, 18004000, 18004130, 18003880, 18004010, 18004140, 18003890, 18004020, 18004150, 18003770, 18003900, 18004030, 18004160, 18003780, 18004040, 18004170, 18003790, 18004050, 18004180, 18003800, 18004060, 18004190, 18003810, 18003940, 18004200, 18003820, 18003950, 18004080, 18003830, 18003960, 18004090},
    'seen2417': {5006500, 5006470, 5006510, 5006480, 5006520, 5006490, 5006460},
    'seen6417': {18013410, 18013380, 18013540, 18013320, 18013420, 18013390, 18013340},
    'seen6419': {18021440, 18021450, 18021930, 18021490, 18021300, 18021940, 18021470},
    'seen5421': {8003260, 8003270},
}

NAGISA_LATER_DATING=set(range(18107610,18107651,10))|set(range(18108090,18108201,10))

LATER_ROUTE_MESSAGES={
    'seen6444':set(range(18109180,18109241,10))|NAGISA_LATER_DATING,
    'seen0444':{90470,90480,90700,90710,90780,90790,90800,90850},
}

def reason(node):
    source=node['source']
    if source['scene']=='seen6444' and source['text_id'] in NAGISA_LATER_DATING:
        return 'Later Nagisa dating-morning reuse via seen6445; on April 26 the dating path jumps directly to #FUUKO and bypasses this morning'
    if source['text_id'] in LATER_ROUTE_MESSAGES.get(source['scene'],set()):
        return ('Later Nagisa departure montage (the 26th-day flag is disabled only in subsequent chapters)'
                if source['scene']=='seen6444' else 'Later Yukine/Kappei route ending variants outside the current date boundary')
    if source['text_id'] not in EXCLUSIONS.get(source['scene'],set()):return None
    return 'April 22 conditional content' if source['scene']=='seen5421' else 'Custom protagonist name disabled in the official edition'


def remove_dormant(steps,nodes,routes):
    excluded=[n for n in nodes if n['id'] not in routes]
    unexpected=[dict(id=n['id'],source=n['source'],text=n['text']) for n in excluded if not reason(n)]
    assert not unexpected,('Unexpected unreachable source messages',unexpected)
    removed={n['id'] for n in excluded};mapping=[];retained=[]
    for step in steps:
        mapping.append(len(retained))
        if step['kind']!='message' or step['node_id'] not in removed:retained.append(step)
    mapping.append(len(retained))
    for step in retained:
        for key in ['target','false_target']:
            if key in step:step[key]=mapping[step[key]]
    return retained,[n for n in nodes if n['id'] not in removed],[dict(source=n['source'],reason=reason(n)) for n in excluded]
