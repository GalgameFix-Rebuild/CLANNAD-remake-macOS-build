const previewArt = {
  snow: 'opening-v3/snow.png',
  hill: 'opening-v3/nagisa-a.png',
  slope: 'opening-v4/uphill.png',
  classroom: 'chapter-one/BG021A.png',
  dismissal: 'chapter-one/BG021H.png',
  townSunset: 'chapter-one/BG031Y.png',
  homeSunset: 'chapter-one/BG008Y.png',
  townNight: 'chapter-one/BG031N.png',
  dorm: 'chapter-one/BG034N.png',
  dormHall: 'chapter-one/BG045N.png',
  dormRoom: 'chapter-one/BG046N.png',
  classBreak: 'chapter-two/BG021B.png',
  lunchClass: 'chapter-two/BG021E.png',
  schoolHall: 'chapter-two/BG016.png',
  oldHall: 'chapter-two/BG018.png',
  oldWing: 'chapter-two/BG020.png',
  emptyClass: 'chapter-two/BG023.png',
  courtyard: 'chapter-two/BG024.png',
  cafeteria: 'chapter-two/BG025.png',
  library: 'chapter-two/BG027.png',
  kotomi: 'chapter-two/FGKT01A.png',
  kotomiLunch: 'chapter-two/FGKT01B.png',
  kotomiGoodbye: 'chapter-two/FGKT01C.png',
  classAfternoon: 'april16-18/BG021.png',
  club: 'april16-18/BG022.png',
  livingRoom: 'april16-18/BG010.png',
  room: 'april16-18/BG009.png',
  schoolRoad: 'april16-18/BG033A.png',
  sky: 'april16-18/BG080.png',
  fuko: 'april16-18/FGFU01A.png',
  winter: 'after01/BG315.png',
  bakery: 'april19-21/BG007.png',
  bakeryExterior: 'april19-21/BG001.png',
  furukawaHome: 'april27/BG002.png',
  night: 'april29/BG006N1.png',
  dango: 'after02/BG003N1H.png',
  adviser: 'after03/BG004AN1.png',
};

const previewScenes = {};
const previewDiscovered = new Set();

// Each sample follows an excerpt of the exported scene and choice paths.
// The boolean on an option records whether the demo player has taken it.
function registerVisits(period, rows, visited = true) {
  return rows.map(([id, title, art, choices], index) => {
    const options = choices?.map(([label, explored, children]) => ({
      label,
      visits: registerVisits(period, children, visited && explored),
    }));
    previewScenes[id] = { period, title, art: art ? previewArt[art] : null, options };
    if (!options) previewScenes[id].next = rows[index + 1]?.[0];
    if (visited) previewDiscovered.add(id);
    return id;
  });
}

const previewPeriods = [
  ['prologue', 'school', '序章', '', [
    ['snow', '雪原序章', 'snow'],
  ]],
  ['0414', 'school', '4 月 14 日', '星期一', [
    ['hill', '坂道初遇渚', 'hill'],
    ['roll-call', '课堂点名', 'classroom'],
    ['first-dismissal', '放学与校门', 'dismissal'],
    ['first-homeward', '归途与家庭回忆', 'townSunset'],
    ['first-home', '回到家中', 'homeSunset'],
    ['night-town', '夜晚的小镇', 'townNight'],
    ['first-dorm', '学生宿舍', 'dorm'],
    ['first-dorm-hall', '走廊的骚动', 'dormHall'],
    ['first-sunohara', '春原的房间', 'dormRoom'],
    ['late-talk', '夜深的谈话', 'dormRoom'],
    ['tape', '录音带与即兴说唱', 'dormRoom'],
    ['record-tape', '要录些什么？', 'dormRoom', [
      ['录点东西进去覆盖掉', true, [
        ['start-recording', '开始录制', 'dormRoom'],
        ['improvise-choice', '接下来怎么办？', 'dormRoom', [
          ['不玩了。实在太蠢…', false, [['stop-recording', '停止录制', 'dormRoom']]],
          ['随便想点词出来', true, [['improvise', '即兴说唱', 'dormRoom']]],
        ]],
      ]],
      ['还是算了', true, [['leave-tape', '放下录音带', 'dormRoom']]],
    ]],
  ]],
  ['0415', 'school', '4 月 15 日', '星期二', [
    ['morning-class', '早晨的教室', 'classroom'],
    ['class-break', '藤林椋的课间事件', 'classBreak'],
    ['no-tape', '没有录音的早晨', 'classBreak'],
    ['skip-class', '翘课，还是上课？', 'classBreak', [
      ['翘课', true, [
        ['corridor', '旧校舍·翘课', 'oldHall'],
        ['empty-classroom', '空教室的午睡', 'emptyClass'],
        ['library', '图书室·一之濑琴美', 'kotomi'],
        ['library-choice', '吃，还是拒绝？', 'kotomiLunch', [
          ['吃', true, [
            ['accept-food', '尝一点', 'kotomiLunch'],
            ['goodbye-kotomi', '告别琴美', 'library'],
            ['lunch-after-skip', '翘课后的午休', 'lunchClass'],
          ]],
          ['拒绝', false, [
            ['refuse-food', '拒绝琴美', 'kotomiLunch'],
            ['goodbye-after-refusal', '告别琴美', 'library'],
          ]],
        ]],
      ]],
      ['上课', true, [
        ['stay-in-class', '留在课堂', 'classroom'],
        ['lunch-after-class', '上课后的午休', 'lunchClass'],
        ['cafeteria-seats', '食堂里的座位', 'cafeteria'],
        ['lunch-hall', '午休的走廊', 'schoolHall'],
        ['courtyard-choice', '要去中庭吗？', 'oldHall', [
          ['前往中庭', true, [['nagisa-lunch', '中庭里的渚', 'courtyard']]],
          ['还是算了', true, [['afternoon-class', '回到下午的课堂', 'oldHall']]],
        ]],
      ]],
    ]],
  ]],
  ['0416', 'school', '4 月 16 日', '星期三', [
    ['second-period', '迟到后的第二节课', 'classroom'],
    ['before-fourth', '第四节课前', 'classAfternoon'],
    ['skip-again', '还要翘课吗？', 'classAfternoon', [
      ['翘课', true, [
        ['corridor-apr16', '旧校舍·翘课', 'oldHall'],
        ['nap-apr16', '空教室的午睡', 'emptyClass'],
        ['library-apr16', '图书室·一之濑琴美', 'kotomi'],
      ]],
      ['还是算了', true, [
        ['attend-apr16', '继续上课', 'classAfternoon'],
        ['lunch-room-apr16', '午休的教室', 'lunchClass'],
        ['lunch-bread-apr16', '食堂买面包', 'cafeteria'],
        ['lunch-courtyard-apr16', '中庭午餐', 'courtyard'],
        ['sky-apr16', '两人仰望天空', 'sky'],
      ]],
    ]],
  ]],
  ['0417', 'school', '4 月 17 日', '星期四', [
    ['wake-apr17', '梦醒的早晨', null],
    ['living-room-apr17', '清晨的客厅', 'livingRoom'],
    ['slope-apr17', '坂道再会', 'slope'],
    ['ryou-invite', '椋的邀约', 'classBreak'],
    ['cafeteria-apr17', '食堂', 'cafeteria'],
    ['quiet-sunohara', '消沉的春原', 'classBreak'],
    ['after-school-apr17', '放学', 'dismissal'],
    ['find-nagisa', '寻找渚', 'club'],
    ['wait-or-search', '要出去寻找吗？', 'club', [
      ['出去寻找', true, [
        ['next-door', '隔壁的教室', 'oldWing'],
        ['where-to-search', '去哪里找？', 'oldWing', [
          ['去隔壁教室看看', true, [
            ['girl-in-classroom', '空教室里的少女', 'emptyClass'],
            ['wooden-star', '雕刻木制星星', 'fuko'],
          ]],
          ['去别的地方找找', false, [['go-courtyard-apr17', '前往中庭', 'courtyard']]],
        ]],
      ]],
      ['继续等待', true, [['waiting-poster', '准备演剧部海报', 'club']]],
    ]],
  ]],
  ['0418', 'school', '4 月 18 日', '星期五', [
    ['morning-apr18', '清晨', 'room'],
    ['father-apr18', '客厅里的父亲', 'livingRoom'],
    ['school-road-apr18', '上学路上的异样', 'schoolRoad'],
    ['first-period-apr18', '第一节课', 'classroom'],
    ['sunohara-plan-apr18', '春原的提议', 'classBreak'],
    ['old-wing-apr18', '旧校舍里的去处', 'oldWing'],
    ['choose-room-apr18', '要去哪里？', 'oldWing', [
      ['图书室', true, [
        ['meet-kotomi-apr18', '走廊遇见琴美', 'oldWing'],
        ['paper-scent', '图书室的纸香', 'library'],
        ['wake-kotomi', '怎么叫醒琴美？', 'library', [
          ['翻她的书', true, [['turn-page', '翻开书页', 'library']]],
          ['叫她名字', true, [['call-kotomi', '叫琴美的名字', 'library']]],
          ['戳她的脸', false, [['surprise-kotomi', '试着叫醒琴美', 'library']]],
        ]],
      ]],
      ['空教室', true, [
        ['next-door-fuko', '隔壁的风子', 'oldWing'],
        ['fuko-in-corner', '教室角落里的少女', 'emptyClass'],
      ]],
      ['回教室', true, [['return-apr18', '折返旧校舍', 'oldWing']]],
    ]],
  ]],
  ['after-01', 'after', '开篇', 'After Story', [
    ['winter-walk', '雪中的前行', 'winter'],
    ['small-help', '小小生命的帮助', 'winter'],
    ['bakery-morning', '面包店的清晨', 'bakery'],
    ['after-graduation', '毕业之后', null],
    ['akio-proposal', '秋生的提议', 'furukawaHome'],
    ['start-work', '开始在店里工作', null],
    ['spring-break-end', '春假结束后的安排', 'bakery'],
    ['nagisa-bakery', '面包店里的渚', 'bakery'],
    ['apron', '围裙与招呼', 'bakery'],
    ['work-together', '两个人一起工作的未来', 'bakery'],
  ]],
  ['after-02', 'after', '4 月 5 日', '开学典礼', [
    ['first-assembly', '开学典礼的早上', 'bakeryExterior'],
    ['watch-nagisa-school', '目送渚独自返校', 'bakeryExterior'],
    ['night-worry', '夜间的担心', 'night'],
    ['dango-nagisa', '抱着团子玩偶的渚', 'dango'],
    ['new-class', '留级后的新班级', 'dango'],
    ['new-adviser-search', '寻找新的演剧部顾问', 'dango'],
    ['new-friends', '新的朋友与社团', 'dango'],
    ['listen-nagisa', '倾听与陪伴', 'dango'],
    ['school-stories', '没能听到的校园趣事', null],
  ]],
  ['after-03', 'after', '4 月 6 日', '演剧部顾问', [
    ['adviser-news', '演剧部顾问的消息', 'adviser'],
    ['after-school-request', '放学后的请求', 'adviser'],
    ['reluctant-adviser', '不情愿的顾问', 'adviser'],
    ['principal-appointment', '教头的任命', 'adviser'],
    ['need-new-members', '仍需招募新部员', 'adviser'],
  ]],
].map(([id, book, title, context, rows]) => ({ id, book, title, context, entries: registerVisits(id, rows) }));

const resumeVisit = 'corridor';
const previewPeriodIndex = new Map(previewPeriods.map(period => [period.id, period]));

// School dates are linked by witnessed paths with intermediate scenes omitted.
const previewContinuations = new Map([
  ['snow', { period: '0414', skipped: true }],
  ['leave-tape', { period: '0415', skipped: true }],
  ['afternoon-class', { period: '0416', skipped: true }],
  ['sky-apr16', { period: '0417', skipped: true }],
  ['waiting-poster', { period: '0418', skipped: true }],
  ['work-together', { period: 'after-02' }],
  ['school-stories', { period: 'after-03' }],
]);

for (const [visit, { period }] of previewContinuations) {
  previewScenes[visit].next = previewPeriodIndex.get(period).entries[0];
}
