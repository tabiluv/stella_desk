//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, AppsOn, Config, Island};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
/// 재생이 끊겨도 이만큼은 이어지는 것으로 봄: 영상이 넘어가거나 재생 위치를 옮길 때
pub const HOLD: Duration = Duration::from_millis(6000);

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
    /// 멤버 목록: 방송과 오늘 일정
    Lives,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Tray,
    Wifi,
    Bluetooth,
    Sound,
    Power,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Power,
    /// The languages to choose from.
    Language,
    /// 설치된 글꼴 고르기
    Font,
    /// 알약에 먼저 보일 멤버 고르기
    First,
    /// 시작 버튼 로고의 멤버 고르기
    Logo,
    /// 캘린더에 일정을 보일 멤버 고르기, 여럿
    Calendar,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// 스텔라이브: 방송, 일정, 로고
    Stella,
    General,
    Look,
    Bar,
    Home,
    Search,
    Alerts,
    Keys,
    Feeds,
    Privacy,
    About,
}
impl Page {
    pub const ALL: [Page; 11] = [Page::Stella, Page::General, Page::Look, Page::Bar, Page::Home, Page::Search, Page::Alerts, Page::Keys, Page::Feeds, Page::Privacy, Page::About];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Name,
    Filter,
    /// The search in what was copied.
    Clips,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    Tint,
    IconSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    ChooseIcon(String),
    /// 지금 언어의 언어 파일을 꺼내서 엶
    EditTexts,
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    /// 시작 메뉴를 닫고 홈 패널에서 그날을 엶
    OpenDay(Date),
    Month,
    /// StelLight 일정을 지금 다시 받음
    RefreshPlans,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    /// 프로그램을 인수와 함께 실행
    Run(String, String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    /// 오픈 소스 라이선스 글을 엶
    Licenses,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
    /// 스텔라이브 멤버의 얼굴
    Member(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
    /// 해당 멤버의 방송
    Live(String),
    /// 멤버의 방송 일정 알림: 멤버 id와 그날
    Schedule(String, Date),
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    /// When it starts, and its title.
    Next(i64, String),
    /// 해당 멤버 방송 중
    Live(String),
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,
    /// Windows 계정 사진
    pub me: Option<Rc<Bitmap>>,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    /// Windows가 알려 준 그대로. 표시를 껐으면 `track`과 `players`는 비어 있음
    pub heard: (Option<os::media::Track>, Vec<os::media::Player>),
    /// 가사를 물어본 노래(제목과 가수)와 받은 가사. 아직 안 왔거나 없으면 빈 목록
    /// 재생이 끊겼다고 들은 때. 곧 다시 이어지는지 보는 동안만 있음
    pub dropped: Option<Instant>,
    pub lyrics: ((String, String), Vec<smooth_core::lyrics::Line>),
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    pub tray: Vec<os::tray::Icon>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    /// 캘린더에 보일 일정: 스텔라이브 일정과 Windows 캘린더를 합친 것
    pub events: Vec<Event>,
    /// 오른쪽 클릭 메뉴를 연 앱의 점프 목록
    pub jump: (String, Vec<os::jump::Jump>),
    /// 멤버 id와 일정
    pub stella_events: Vec<(String, Event)>,
    pub system_events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    /// 멤버별 최근 방송 상태
    pub lives: BTreeMap<String, smooth_core::stella::Live>,
    /// 설치된 글꼴 이름, 설정을 열 때 읽음
    pub fonts: Vec<String>,
    /// 멤버별 오늘 일정
    pub schedule: BTreeMap<String, smooth_core::stella::Plan>,
    /// 일정을 마지막으로 물은 때
    pub schedule_at: Option<Instant>,
    /// StelLight 일정 요청 번호: 늦게 온 응답을 거르기 위함
    pub plans_seq: u64,
    /// StelLight 일정을 묻는 중
    pub plans_asking: bool,
    /// 마지막으로 StelLight 일정을 받은 때 (local)
    pub plans_checked: Option<i64>,
    /// 마지막 StelLight 일정 요청이 실패함
    pub plans_failed: bool,
    /// 이미 알린 방송 일정: 멤버 id, 시작 시각, 제목
    pub reminded: HashSet<String>,
    /// 시작 버튼 로고의 색
    pub logo_tint: Option<Color>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    /// 그날 일정 목록을 얼마나 내렸는지
    pub agenda_scroll: f32,
    /// 휠로 정한 목표. `agenda_scroll`이 그쪽으로 미끄러져 감
    pub agenda_to: f32,
    /// 탭을 옮긴 방향: 새 목록이 들어오는 쪽. 오른쪽 탭으로 가면 1
    pub swipe: f32,
    /// 다른 패널이 열려 잠시 비켜 둔 설정 창
    pub parked: Option<(What, isize, smooth_core::Rect)>,
    /// 지워지는 중인 알림과 시작한 때. 번호가 없으면 전부
    pub leaving: Option<(Option<u32>, Instant)>,
    pub month: bool,
    /// 홈 패널이 펼쳐지는 섬: 누른 곳(알약 또는 시계)
    pub home_at: Island,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            me: None,
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            heard: (None, vec![]),
            dropped: None,
            lyrics: Default::default(),
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            tray: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            lives: Default::default(),
            fonts: vec![],
            schedule: Default::default(),
            schedule_at: None,
            plans_seq: 0,
            plans_asking: false,
            plans_checked: None,
            plans_failed: false,
            reminded: Default::default(),
            stella_events: vec![],
            jump: (String::new(), vec![]),
            system_events: vec![],
            logo_tint: None,
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            tab: Tab::Notes,
            day: Date::of(now),
            agenda_scroll: 0.0,
            agenda_to: 0.0,
            swipe: 1.0,
            parked: None,
            leaving: None,
            month: true,
            home_at: Island::Pill,
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            autostart: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    /// 조합 중인 글자도 들어 있음: 한글은 글자를 다 쓰기 전에도 찾음
    pub fn draft(&self, f: Field) -> std::borrow::Cow<'_, str> {
        match self.drafts.get(&f) {
            Some(t) if t.composing() => t.display_text().into(),
            Some(t) => t.text.as_str().into(),
            None => "".into(),
        }
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    /// 방송 중인 멤버, 먼저 보일 순서
    pub fn on_air(&self) -> Vec<smooth_core::stella::Member> {
        if !self.cfg.stella.live || self.lives.values().all(|l| !l.open) {
            return vec![];
        }
        let all = self.cfg.stella.members();
        smooth_core::stella::on_air(&all, &self.lives, &self.cfg.stella.favourites()).into_iter().cloned().collect()
    }
    /// 두 곳의 일정을 시작 순으로 합침
    pub fn merge_events(&mut self) {
        let hidden = &self.cfg.stella.hidden;
        self.events = self.stella_events.iter().filter(|(id, _)| !hidden.contains(id)).map(|(_, e)| e).chain(&self.system_events).cloned().collect();
        self.events.sort_by_key(|e| e.start);
    }
    /// 방송이 스텔라버블을 차지한 동안 재생 중인 음악은 옆의 버블로 감
    pub fn side_music(&self) -> bool {
        self.cfg.stella.over_music && self.playing() && !self.on_air().is_empty()
    }
    /// 재생 중인지. 방금까지 재생했으면 잠깐 끊겨도 재생 중으로 봄
    pub fn playing(&self) -> bool {
        self.track.as_ref().is_some_and(|t| t.playing || self.dropped.is_some_and(|d| d.elapsed() < HOLD))
    }
    /// 막대에 놓을 섬의 순서: 설정한 순서에 음악 버블을 더함
    pub fn order(&self) -> Vec<Island> {
        let mut v = self.cfg.bar.order.clone();
        if let Some(at) = v.iter().position(|i| *i == Island::Pill).filter(|_| self.side_music()) {
            v.insert(at + 1, Island::Music);
        }
        v
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let playing = self.playing();
        let live = self.on_air().into_iter().next().filter(|_| self.cfg.stella.over_music || !playing);
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if let Some(m) = live {
            Pill::Live(m.id)
        } else if playing {
            Pill::Media
        } else if let Some((start, title)) = self.next_event() {
            Pill::Next(start, title.into())
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within the hour, own ones included.
    fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 3600).contains(&e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        // 같은 시각이면 시작 버튼 로고의 멤버와 즐겨찾기가 먼저
        let fav = self.cfg.stella.favourites();
        let rank = |title: &str| self.stella_events.iter().find(|(_, e)| e.title == title).and_then(|(id, _)| fav.iter().position(|f| f == id)).unwrap_or(usize::MAX);
        v.sort_by(|a, b| a.0.cmp(&b.0).then(rank(&a.2).cmp(&rank(&b.2))).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
    /// 곧 시작하는 즐겨찾기 멤버의 시간 있는 StelLight 일정 하나.
    /// (알림 열쇠, 멤버 id, 제목, 시작 시각, 날짜) 이미 알린 일정은 건너뜀
    pub fn due_reminder(&self, minutes: u32) -> Option<(String, String, String, i64, Date)> {
        if minutes == 0 || !self.cfg.stella.schedule {
            return None;
        }
        let limit = i64::from(minutes) * 60;
        let fav = self.cfg.stella.favourites();
        let mut due: Option<(i64, String, String, String, i64, Date)> = None;
        for (id, e) in &self.stella_events {
            if e.all_day || !fav.contains(id) {
                continue;
            }
            let left = e.start - self.now;
            if left <= 0 || left > limit {
                continue;
            }
            let key = format!("{}:{}:{}", id, e.start, e.title);
            if self.reminded.contains(&key) {
                continue;
            }
            if due.as_ref().is_none_or(|d| left < d.0) {
                due = Some((left, key, id.clone(), e.title.clone(), e.start, Date::of(e.start)));
            }
        }
        due.map(|(_, key, id, title, start, day)| (key, id, title, start, day))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_shows_who_is_on_air() {
        use smooth_core::stella::Live;
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let on = |viewers| Live { open: true, viewers, ..Default::default() };
        assert_eq!(st.pill(), Pill::Idle);
        st.lives = [("rin".to_string(), on(900)), ("tabi".to_string(), on(100)), ("yuni".to_string(), Live::default())].into();
        assert_eq!(st.pill(), Pill::Live("rin".into()));
        st.cfg.stella.favour("tabi");
        assert_eq!(st.pill(), Pill::Live("tabi".into()));
        st.cfg.stella.favour("tabi");
        assert_eq!(st.pill(), Pill::Live("rin".into()));
        st.cfg.stella.first = "tabi".into();
        assert_eq!(st.pill(), Pill::Live("tabi".into()));
        // 시작 버튼 로고는 순서를 바꾸지 않음
        st.cfg.stella.pin("tabi");
        st.cfg.stella.logo = "tabi".into();
        assert_eq!(st.pill(), Pill::Live("rin".into()));
        st.cfg.stella.pin("tabi");
        assert_eq!(st.pill(), Pill::Live("tabi".into()));
        // 음악 우선 여부는 설정에 따름
        st.track = Some(os::media::Track {
            app: String::new(),
            title: "Song".into(),
            artist: String::new(),
            cover: None,
            playing: true,
            position: 0.0,
            duration: 0.0,
            at: Instant::now(),
            can_next: false,
            can_prev: false,
            can_seek: false,
            sources: 1,
        });
        assert_eq!(st.pill(), Pill::Live("tabi".into()));
        // 방송이 버블을 차지하면 음악은 바로 옆 버블로 감
        let at = st.order().iter().position(|i| *i == Island::Pill).unwrap();
        assert!(st.side_music() && st.order()[at + 1] == Island::Music);
        st.cfg.stella.over_music = false;
        assert_eq!(st.pill(), Pill::Media);
        assert!(!st.side_music() && !st.order().contains(&Island::Music));
        st.track = None;
        st.cfg.stella.live = false;
        assert_eq!(st.pill(), Pill::Idle);
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 30);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 30);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
    /// 방송 리마인더는 즐겨찾기 멤버의 시간 있는 StelLight 일정만, 한 번씩
    #[test]
    fn reminders_only_for_favourite_members_timed_plans() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.now = d.at(12 * 60);
        let e = |title: &str, start: i64, all_day: bool| Event { title: title.into(), place: String::new(), start, end: start + 3600, all_day };
        st.cfg.stella.favour("yuni");
        st.cfg.stella.favour("hina");
        st.stella_events = vec![
            ("yuni".into(), e("아야츠노 유니: 게임 방송", d.at(12 * 60 + 5), false)),
            ("yuni".into(), e("아야츠노 유니: 지난 방송", d.at(11 * 60 + 59), false)),
            ("yuni".into(), e("아야츠노 유니: 먼 방송", d.at(12 * 60 + 30), false)),
            ("hina".into(), e("시라유키 히나: 종일", d.at(12 * 60 + 2), true)),
            ("hina".into(), e("시라유키 히나: 노래", d.at(12 * 60 + 3), false)),
            ("tabi".into(), e("아라하시 타비: 게임", d.at(12 * 60 + 1), false)),
        ];
        // 가장 임박한 즐겨찾기 멤버의 시간 있는 일정부터
        let (key, id, title, start, day) = st.due_reminder(10).unwrap();
        assert_eq!((id.as_str(), title.as_str(), start, day), ("hina", "시라유키 히나: 노래", d.at(12 * 60 + 3), d));
        st.reminded.insert(key);
        let (key, id, ..) = st.due_reminder(10).unwrap();
        assert_eq!(id, "yuni");
        st.reminded.insert(key);
        // 같은 일정은 다시 알리지 않음
        assert!(st.due_reminder(10).is_none());
        assert!(st.due_reminder(0).is_none());
        st.cfg.stella.schedule = false;
        assert!(st.due_reminder(10).is_none());
    }
}
