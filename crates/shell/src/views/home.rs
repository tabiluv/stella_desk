//! The pill's main panel: music, timer, things kept, the day.
use super::bar::{greeting, music_color};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Align;
use smooth_core::date::{clock, countdown, minutes};
use smooth_core::i18n::{capital, long_date, tr, weekday_short};
use smooth_core::stash::StashKind;
use smooth_core::{rect, Rect};

const W: f32 = 456.0;
const PAD: f32 = 18.0;
const LIST: f32 = 186.0;
/// 화면이 넓으면 두 단: 왼쪽에 알림·할 일·보관함, 오른쪽에 캘린더
const COL: f32 = 400.0;
const GAP: f32 = 16.0;
const WIDE: f32 = PAD * 2.0 + COL * 2.0 + GAP;
/// 두 단일 때 왼쪽 목록의 최소 높이
const TALL: f32 = 320.0;
/// 달력 아래에 늘 보여 주는 일정 줄 수: 한 단, 두 단. 넘치면 휠로 내려 봄
const FEW: usize = 4;
const MANY: usize = 5;
fn two(st: &State, ctx: Ctx) -> bool {
    st.cfg.home.calendar && tab(st).is_some() && ctx.w >= WIDE + 48.0
}

fn tabs(st: &State) -> Vec<Tab> {
    let h = &st.cfg.home;
    // 알림이 먼저
    [(h.notifications, Tab::Notes), (h.todo, Tab::Todo), (h.stash, Tab::Stash)].into_iter().filter(|t| t.0).map(|t| t.1).collect()
}
/// The tab on show; the chosen one may have been switched off.
fn tab(st: &State) -> Option<Tab> {
    let t = tabs(st);
    t.iter().copied().find(|x| *x == st.tab).or(t.first().copied())
}
/// 한 달은 4·5·6주 어느 달이든 늘 6주로 그리고 크기도 그에 맞춤
const MONTH_WEEKS: usize = 6;
fn weeks(_st: &State, month: bool) -> usize {
    if month {
        MONTH_WEEKS
    } else {
        1
    }
}
/// 달력 한 주의 높이
const WEEK: f32 = 42.0;
/// 그날 일정 한 줄의 높이
const SLOT: f32 = 48.0;
fn calendar_height(weeks: usize, rows: usize) -> f32 {
    34.0 + 22.0 + weeks as f32 * WEEK + 8.0 + rows as f32 * SLOT + 8.0 + 40.0
}
/// 주어진 높이에 들어가는 달력: 한 달 전체인지와 일정 줄 수. 모자라면 일정 줄부터 줄이고, 그래도 모자라면 한 주만
fn fit(st: &State, room: f32, rows: usize) -> (bool, usize) {
    if st.month {
        let w = weeks(st, true);
        if let Some(n) = (1..=rows).rev().find(|n| calendar_height(w, *n) <= room + 0.5) {
            return (true, n);
        }
    }
    (false, (1..=rows).rev().find(|n| calendar_height(1, *n) <= room + 0.5).unwrap_or(1))
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    let h = &st.cfg.home;
    let mut y = PAD + 50.0 + 12.0;
    if h.media && st.track.is_some() {
        y += 116.0 + 10.0;
        if lyrics_on(st) {
            y += LYRICS + 10.0;
        }
    }
    if h.timer {
        y += 52.0 + 10.0;
    }
    if two(st, ctx) {
        // 왼쪽은 목록이 남는 높이를 다 쓰고, 오른쪽은 달 전체와 그날 일정
        let most = ctx.h - 24.0;
        let top = PAD + 50.0 + 12.0;
        let left = y + 36.0 + 10.0 + TALL;
        let right = top + calendar_height(weeks(st, st.month), MANY);
        return (WIDE, (left.max(right) + PAD - 4.0).min(most));
    }
    if tab(st).is_some() {
        y += 36.0 + 10.0 + LIST + 10.0;
    }
    let most = ctx.h - 24.0;
    if h.calendar {
        let (month, rows) = fit(st, most - y - (PAD - 4.0), FEW);
        y += calendar_height(weeks(st, month), rows) + PAD - 4.0;
    }
    (W, y.min(most))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let h = &st.cfg.home;
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(50.0);
    a.cut_top(12.0);
    let set = head.cut_right(36.0);
    ui.icon_button(set.center(34.0, 34.0), g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General)));
    if let Some(r) = st.update.newer() {
        let b = head.cut_right(36.0).center(30.0, 30.0);
        ui.p.fill(b, 15.0, c.accent.alpha(0.18));
        ui.p.icon(g::DOWNLOAD, b, 14.0, c.accent);
        ui.spot(b, &tr("Update to {}").replace("{}", &r.version.to_string()), 15.0, Act::Open(What::Update));
        head.cut_right(8.0);
    }
    let time = st.clock(minutes(st.now));
    let w = ui.p.measure(&time, 30.0, 600) + 6.0;
    ui.right(&time, head.cut_right(w), 30.0, 600, c.text);
    head.cut_right(10.0);
    ui.text(&greeting(st), rect(head.x, head.y + 2.0, head.w, 26.0), 19.0, 600, c.text);
    ui.text(&capital(&long_date(st.today())), rect(head.x, head.y + 28.0, head.w, 18.0), 12.5, 400, c.dim);

    // 넓으면 두 단: 왼쪽 단에 음악·타이머·목록, 오른쪽 단에 캘린더
    let wide = a.w > W;
    let side = if wide {
        let l = a.cut_left(COL);
        a.cut_left(GAP);
        std::mem::replace(&mut a, l)
    } else {
        a
    };
    if h.media && st.track.is_some() {
        media(ui, a.cut_top(116.0));
        a.cut_top(10.0);
        if lyrics_on(st) {
            lyrics(ui, a.cut_top(LYRICS));
            a.cut_top(10.0);
        }
    }
    if h.timer {
        timer(ui, a.cut_top(52.0));
        a.cut_top(10.0);
    }
    if let Some(on) = tab(st) {
        let items: Vec<_> = tabs(st)
            .into_iter()
            .map(|t| {
                let (name, n) = match t {
                    Tab::Stash => (tr("Stash"), 0),
                    Tab::Todo => (tr("To do"), st.todos.iter().filter(|t| !t.done).count()),
                    Tab::Notes => (tr("Notifications"), st.unread()),
                };
                (if n > 0 { format!("{name}  {n}") } else { name.to_string() }, t == on, Act::Tab(t))
            })
            .collect();
        ui.segments(a.cut_top(36.0), &items);
        a.cut_top(10.0);
        let mut list = if wide { a } else { a.cut_top(LIST) };
        a.cut_top(10.0);
        if on == Tab::Todo {
            ui.field(list.cut_bottom(36.0), Field::Todo, tr("Add a to-do"), Some(g::ADD), 13.0);
            list.cut_bottom(6.0);
        }
        let rows = rows(st, on);
        if rows == 0 {
            match on {
                Tab::Stash => ui.empty(list, g::STASH, tr("Nothing here yet"), tr("What you copy waits here for you")),
                Tab::Todo => ui.empty(list, g::TODO, tr("All done"), tr("Write down what you must not forget")),
                Tab::Notes if st.notes_denied => {
                    ui.empty(rect(list.x, list.y, list.w, list.h - 40.0), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
                    let b = rect(list.cx() - 80.0, list.bottom() - 44.0, 160.0, 32.0);
                    ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
                }
                Tab::Notes => ui.empty(list, g::BELL, tr("No notifications"), tr("Enjoy the quiet")),
            }
        } else {
            let extra = if on == Tab::Todo { 0.0 } else { 34.0 };
            ui.out.body = Some((list, rows as f32 * row_height(on) + extra));
        }
    }
    if h.calendar {
        if wide {
            calendar(ui, side, MANY);
        } else {
            calendar(ui, a, FEW);
        }
    }
}

fn player_target(st: &State, source: &str) -> Option<Act> {
    if source.is_empty() {
        return None;
    }
    let windows = st.wins.iter().filter_map(|w| Some((st.owner.get(&w.hwnd)?.as_str(), w.aumid.as_str(), w.exe.as_str())));
    if let Some(id) = smooth_core::tasks::media_owner(source, windows) {
        return Some(Act::App(id.to_owned()));
    }
    let apps: Vec<(&str, &str)> = st.apps.iter().map(|a| (a.id.as_str(), a.target.as_str())).collect();
    let idx = smooth_core::tasks::match_app(source, source, &apps)?;
    Some(Act::Launch(st.apps[idx].id.clone()))
}

/// 음악 버블에서 펼쳐지는 패널의 크기: 음악 카드 하나
pub const MUSIC: (f32, f32) = (420.0, 136.0);

/// 가사 칸과 그 한 줄의 높이, 줄이 넘어가는 데 걸리는 시간(초)
pub const LYRICS: f32 = 112.0;
const LINE: f32 = 28.0;
const TURN: f64 = 0.35;

pub fn lyrics_on(st: &State) -> bool {
    st.track.is_some() && !st.lyrics.1.is_empty()
}
/// 가사를 다시 그릴 때까지(ms): 줄이 넘어가는 동안은 매 장면, 아니면 다음 줄이 시작할 때
pub fn lyrics_wait(lines: &[smooth_core::lyrics::Line], now: f64) -> u64 {
    let i = smooth_core::lyrics::current(lines, now);
    if i.is_some_and(|i| now - lines[i].at < TURN) {
        return 16;
    }
    let next = lines.get(i.map_or(0, |i| i + 1)).map(|l| l.at - now);
    next.map_or(1000, |s| ((s.max(0.0) * 1000.0) as u64).clamp(16, 1000))
}
/// 지금 부르는 줄이 가운데에 또렷하게, 앞뒤 줄은 흐리게. 줄이 바뀌면 한 줄만큼 밀려 올라감
pub(super) fn lyrics(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let lines = &st.lyrics.1;
    let now = t.now();
    let pos = match smooth_core::lyrics::current(lines, now) {
        Some(i) => {
            let k = ((now - lines[i].at) / TURN).clamp(0.0, 1.0) as f32;
            i as f32 - (1.0 - k).powi(3)
        }
        None => -0.5,
    };
    ui.p.fill(r, 18.0, music_color(st).alpha(0.08));
    ui.p.clip(r);
    for (j, l) in lines.iter().enumerate() {
        let far = (j as f32 - pos).abs();
        let y = r.cy() - LINE / 2.0 + (j as f32 - pos) * LINE;
        if y + LINE < r.y || y > r.y + r.h {
            continue;
        }
        let col = c.dim.mix(c.text, (1.0 - far).clamp(0.0, 1.0)).alpha((1.0 - far / 2.6).clamp(0.0, 1.0));
        let text = if l.text.is_empty() { "♪" } else { &l.text };
        ui.text(text, rect(r.x + 16.0, y, r.w - 32.0, LINE), 15.0, 700, col);
    }
    ui.p.unclip();
}

pub(super) fn media(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = &st.track else { return };
    let tint = music_color(st);
    let open = player_target(st, &t.app);
    ui.p.fill_gradient(r, 18.0, &[(0.0, tint.alpha(0.26)), (1.0, tint.alpha(0.07))], true);
    let mut a = r.inset(12.0, 12.0);
    let cover = a.cut_left(92.0);
    match &st.cover {
        Some(k) => ui.p.image(&k.1, cover, 13.0, 1.0),
        None => {
            ui.p.fill(cover, 13.0, c.track);
            ui.picture(&IconRef::App(t.app.clone()), cover.center(44.0, 44.0));
        }
    }
    if let Some(act) = &open {
        let s = ui.spot(cover, tr("Open"), 13.0, act.clone());
        s.detail = t.title.clone();
    }
    a.cut_left(14.0);
    let mut top = a.cut_top(40.0);
    if t.sources > 1 {
        let b = top.cut_right(30.0);
        ui.icon_button(rect(b.x, b.y, 28.0, 28.0), g::CAST, tr("Another player"), Act::Media(smooth_platform::media::Cmd::Other));
    }
    let artist = if t.artist.is_empty() { tr("Unknown artist") } else { &t.artist };
    ui.text(&t.title, rect(top.x, top.y, top.w, 21.0), 14.5, 600, c.text);
    ui.text(artist, rect(top.x, top.y + 20.0, top.w, 18.0), 12.5, 400, c.dim);
    if let Some(act) = open {
        let tw = ui.p.measure(&t.title, 14.5, 600).max(ui.p.measure(artist, 12.5, 400));
        let hit = rect(top.x - 4.0, top.y, (tw + 8.0).min(top.w + 4.0), top.h);
        let s = ui.spot(hit, tr("Open"), 8.0, act);
        s.detail = t.title.clone();
    }
    let mut keys = a.cut_bottom(32.0);
    let now = t.now();
    if t.duration > 0.0 {
        let line = rect(a.x, a.y + 3.0, a.w, 14.0);
        let bar = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        let v = (now / t.duration) as f32;
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x, bar.y, (bar.w * v).max(4.0), 4.0), 2.0, tint);
        if t.can_seek {
            ui.p.circle(bar.x + bar.w * v, bar.cy(), 5.0, tint.mix(c.text, 0.3));
            let s = ui.spot(line, tr("Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
        let w = 56.0;
        ui.text(&countdown(now as i64), keys.cut_left(w), 11.5, 400, c.dim);
        ui.right(&countdown(t.duration as i64), keys.cut_right(w), 11.5, 400, c.dim);
    }
    use smooth_platform::media::Cmd;
    transport_keys(ui, keys, t.playing, t.can_prev.then_some(Cmd::Prev), Some(Cmd::Toggle), t.can_next.then_some(Cmd::Next));
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

fn timer(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.card(r);
    let mut a = r.inset(10.0, 9.0);
    if let Some(t) = &st.timer {
        let left = t.left().as_secs_f32();
        let ring = a.cut_left(34.0);
        ui.p.ring(ring.cx(), ring.cy(), 13.0, 3.2, left / t.total.max(1) as f32, c.accent, c.track);
        a.cut_left(10.0);
        ui.text(&countdown(left.ceil() as i64), a.cut_left(86.0), 20.0, 600, c.text);
        ui.icon_button(a.cut_right(34.0), g::CLOSE, tr("End"), Act::TimerStop);
        a.cut_right(4.0);
        let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
        ui.icon_button(a.cut_right(34.0), gl, l, Act::TimerPause);
        ui.text(if t.focus { tr("Focus: alerts are quiet") } else { tr("Timer") }, a, 12.5, 400, c.dim);
        return;
    }
    let focus = a.cut_right(118.0);
    let m = st.cfg.home.focus_minutes;
    ui.button(focus, Some(g::FOCUS), &format!("{} {m}", tr("Focus")), Kind::Primary, Act::Focus);
    a.cut_right(8.0);
    for n in [15, 5] {
        ui.button(a.cut_right(if n > 9 { 62.0 } else { 55.0 }), None, &format!("{n} {}", tr("min")), Kind::Normal, Act::Timer(n * 60)).label = format!("{} {n} {}", tr("Timer"), tr("min"));
        a.cut_right(6.0);
    }
    ui.spot(a, tr("Set a timer"), 10.0, Act::Field(Field::Timer)).role = Role::Field;
    ui.p.icon(g::TIMER, a.cut_left(20.0), 15.0, c.dim);
    a.cut_left(6.0);
    ui.edit(a, Field::Timer, tr("Timer: 1h 30…"), 13.0);
}

/// 알림이 나가는 시간과 빈 곳이 메워지는 시간(초)
const OUT: f32 = 0.18;
const CLOSE: f32 = 0.16;
/// 지워지는 움직임 전체의 길이: 하나를 지울 때는 빈 곳이 메워질 때까지
pub fn leave_time(one: bool) -> f32 {
    if one {
        OUT + CLOSE
    } else {
        OUT
    }
}

fn rows(st: &State, t: Tab) -> usize {
    match t {
        Tab::Stash => st.stash.items.len(),
        Tab::Todo => st.todos.len(),
        Tab::Notes => st.notes.len(),
    }
}
fn row_height(t: Tab) -> f32 {
    match t {
        Tab::Stash => 46.0,
        Tab::Todo => 36.0,
        Tab::Notes => 88.0,
    }
}
pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let Some(t) = tab(st) else { return };
    let mut a = ui.p.area();
    let h = row_height(t);
    match t {
        Tab::Stash => {
            for i in &st.stash.items {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let title = super::clips::title(i);
                let sub = if matches!(i.kind, StashKind::Code { .. }) { super::clips::about(i) } else { String::new() };
                let s = ui.spot(hit, &format!("{}: {title}", tr("Copy")), 12.0, Act::StashCopy(i.id));
                s.alt = Act::Open(What::Menu(Menu::Stash(i.id)));
                s.take = Some(i.id);
                r.cut_left(6.0);
                super::clips::tile(ui, i, r.cut_left(34.0).center(34.0, 34.0), 9.0);
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(28.0, 28.0), g::CLOSE, tr("Delete"), Act::StashDelete(i.id));
                if i.pinned {
                    ui.p.icon(g::PIN, r.cut_right(20.0), 12.0, c.accent);
                }
                ui.right(&ago(st, i.at), r.cut_right(58.0), 11.5, 400, c.faint);
                r.cut_right(8.0);
                if sub.is_empty() {
                    ui.text(&title, r, 13.0, 400, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 5.0, r.w, 20.0), 14.0, 600, c.text);
                    ui.text(&sub, rect(r.x, r.y + 24.0, r.w, 16.0), 11.5, 400, c.dim);
                }
            }
            let [more, clear] = a.center(a.w.min(340.0), 28.0).columns(2, 8.0)[..] else { return };
            ui.button(more, None, tr("Show everything"), Kind::Quiet, Act::Open(What::Clips));
            ui.button(clear, None, tr("Clear everything"), Kind::Quiet, Act::StashClear);
        }
        Tab::Todo => {
            for (i, t) in st.todos.iter().enumerate() {
                let mut r = a.cut_top(h);
                let hit = rect(r.x, r.y + 1.0, r.w, h - 2.0);
                let s = ui.spot(hit, &t.text, 10.0, Act::TodoDone(i));
                s.role = Role::Toggle(t.done);
                r.cut_left(8.0);
                let b = r.cut_left(20.0).center(18.0, 18.0);
                if t.done {
                    ui.p.fill(b, 6.0, c.accent);
                    ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
                } else {
                    ui.p.stroke(b, 6.0, 1.6, c.faint);
                }
                r.cut_left(10.0);
                ui.icon_button(r.cut_right(30.0).center(26.0, 26.0), g::CLOSE, tr("Delete"), Act::TodoDelete(i));
                ui.text(&t.text, r, 13.0, 400, if t.done { c.faint } else { c.text });
            }
        }
        Tab::Notes => {
            // Windows 알림 센터처럼: 카드마다 위에 앱과 시각, 아래에 제목과 내용
            // 지워지는 알림은 오른쪽으로 나가고, 아래 알림이 올라와 빈 곳을 메움
            let leaving = st.leaving.map(|(id, since)| (id, since.elapsed().as_secs_f32()));
            let ease = |t: f32| {
                let t = t.clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let mut up = 0.0;
            for n in &st.notes {
                let mut card = a.cut_top(h).inset(0.0, 3.0).offset(0.0, -up);
                if let Some((_, t)) = leaving.filter(|(id, _)| id.is_none_or(|i| i == n.id)) {
                    card = card.offset(ease(t / OUT) * (card.w + 24.0), 0.0);
                    if leaving.is_some_and(|l| l.0.is_some()) {
                        up += ease((t - OUT) / CLOSE) * h;
                    }
                }
                ui.p.fill(card, 10.0, c.card);
                ui.spot(card, &format!("{}: {}. {}", n.app, n.title, n.body), 10.0, Act::NoteOpen(n.id));
                let mut r = card.inset(12.0, 0.0);
                let mut top = rect(r.x, card.y + 7.0, r.w, 20.0);
                let app = if n.aumid.is_empty() { IconRef::Glyph(g::BELL) } else { IconRef::App(st.sender(n)) };
                ui.picture(&app, top.cut_left(16.0).center(16.0, 16.0));
                top.cut_left(8.0);
                ui.icon_button(rect(card.right() - 30.0, card.y + 4.0, 26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                top.cut_right(22.0);
                let when = ago(st, n.at);
                let w = ui.p.measure(&when, 11.5, 400) + 4.0;
                ui.right(&when, top.cut_right(w), 11.5, 400, c.faint);
                ui.text(&n.app, top, 11.5, 400, c.dim);
                if n.face.is_some() {
                    ui.sender(n, r.cut_right(40.0).center(36.0, 36.0).offset(0.0, 12.0));
                    r.cut_right(8.0);
                }
                let title = if n.title.is_empty() { &n.app } else { &n.title };
                ui.text(title, rect(r.x, card.y + 29.0, r.w, 20.0), 13.0, 600, c.text);
                let body = n.body.replace('\n', " ");
                ui.p.text(&body, rect(r.x, card.y + 48.0, r.w, 30.0), smooth_compose::TextStyle { size: 12.0, weight: 400, align: Align::Left, color: c.dim, wrap: true });
            }
            ui.button(a.center(170.0, 28.0).offset(0.0, -up), None, tr("Clear everything"), Kind::Quiet, Act::NotesClear);
        }
    }
}

fn calendar(ui: &mut Ui, mut a: Rect, most: usize) {
    let (st, c) = (ui.st, ui.c);
    let (whole, slots) = fit(st, a.h + 4.0, most);
    let monday = st.cfg.general.week_starts_monday;
    let today = st.today();
    let mut head = a.cut_top(34.0);
    let step = |n: i64| Act::Day(if whole { st.day.add_months(n as i32) } else { st.day.add(n * 7) });
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Later"), step(1));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Earlier"), step(-1));
    if st.day != today {
        ui.button(head.cut_right(68.0).inset(2.0, 3.0), None, tr("Today"), Kind::Normal, Act::Day(today));
    }
    let title = smooth_core::i18n::month_year(st.day);
    let w = ui.p.measure(&title, 14.0, 600) + 34.0;
    let mut t = head.cut_left(w);
    ui.spot(t.inset(-4.0, 3.0), tr("Whole month"), 9.0, Act::Month).role = Role::Toggle(st.month);
    ui.p.icon(g::DOWN, t.cut_right(20.0), 10.0, c.dim);
    ui.text(&title, t, 14.0, 600, c.text);
    // 월 제목 옆: StelLight 일정을 지금 다시 받음
    if st.cfg.stella.schedule {
        head.cut_left(2.0);
        let r = head.cut_left(26.0).center(26.0, 26.0);
        let col = if st.plans_asking {
            c.accent
        } else if st.plans_failed {
            c.bad
        } else {
            c.dim
        };
        ui.p.icon(g::REFRESH, r, 14.0, col);
        let label = if st.plans_asking { tr("Refreshing…") } else { tr("Refresh") };
        ui.spot(r, label, 13.0, Act::RefreshPlans);
    }

    let first = if whole { smooth_core::date::Date::new(st.day.y, st.day.m, 1) } else { st.day }.week_start(monday);
    let names = a.cut_top(22.0).columns(7, 4.0);
    for (i, r) in names.into_iter().enumerate() {
        ui.center(weekday_short(first.add(i as i64).weekday()).trim_end_matches('.'), r, 11.5, 400, c.faint);
    }
    for week in 0..weeks(st, whole) {
        for (i, r) in a.cut_top(WEEK).inset(0.0, 1.0).columns(7, 4.0).into_iter().enumerate() {
            let d = first.add((week * 7 + i) as i64);
            let on = d == st.day;
            let q = r.center(38.0, 38.0);
            if on {
                ui.p.fill(q, 12.0, c.accent);
            } else if d == today {
                ui.p.stroke(q, 12.0, 1.5, c.accent);
            }
            let col = if on {
                c.on_accent
            } else if whole && d.m != st.day.m {
                c.faint
            } else {
                c.text
            };
            ui.center(&d.d.to_string(), rect(q.x, q.y - 1.0, q.w, q.h - 4.0), 14.0, 600, col);
            for k in 0..st.agenda(d).len().min(3) {
                let n = st.agenda(d).len().min(3) as f32;
                ui.p.circle(q.cx() + (k as f32 - (n - 1.0) / 2.0) * 5.0, q.bottom() - 6.5, 1.7, if on { c.on_accent } else { c.accent });
            }
            ui.spot(q, &long_date(d), 12.0, Act::Day(d)).role = Role::Radio(on);
        }
    }
    a.cut_top(8.0);
    let list = st.agenda(st.day);
    // 다 들어가지 않으면 휠로 내려 봄. 일정 수와 상관없이 늘 같은 높이를 둠
    let view = a.cut_top(slots as f32 * SLOT);
    if list.is_empty() {
        ui.text(tr("Nothing planned"), rect(view.x + 4.0, view.y, view.w - 8.0, 40.0), 13.0, 400, c.dim);
    }
    let members = st.cfg.stella.members();
    let limit = (list.len() as f32 * SLOT - view.h).max(0.0);
    let scroll = st.agenda_scroll.clamp(0.0, limit);
    ui.p.clip(view);
    for (i, (start, end, title, place, own)) in list.iter().enumerate() {
        let slot = rect(view.x, view.y + i as f32 * SLOT - scroll, view.w, SLOT);
        if slot.bottom() <= view.y || slot.y >= view.bottom() {
            continue;
        }
        let mut r = slot.inset(0.0, 2.0);
        if limit > 0.0 {
            r.cut_right(8.0);
        }
        ui.p.fill(r, 11.0, c.card);
        let all_day = end - start >= 86400 || minutes(*start) == 0 && (own.is_some() || end > start && minutes(*end) == 0);
        let past = if all_day { st.day < today } else { *end.max(start) < st.now };
        ui.p.fill(rect(r.x + 7.0, r.y + 8.0, 3.0, r.h - 16.0), 1.5, if past { c.faint } else { c.accent });
        r.cut_left(18.0);
        let when = if all_day { tr("All day").to_string() } else { clock(minutes(*start), st.h24()) };
        // 스텔라의 일정: 사진, 그 옆 위에 이름, 아래에 내용
        let who = st.stella_events.iter().find(|(_, e)| e.title == *title).and_then(|(id, _)| members.iter().find(|m| m.id == *id));
        if let Some(m) = who {
            super::bar::face(ui, m, r.cut_left(34.0).center(32.0, 32.0));
            r.cut_left(10.0);
            let name = super::bar::name(m);
            // 제목이 이름으로 시작하면 이름은 한 번만
            let what = [m.name.as_str(), name.as_str()].iter().find_map(|n| title.strip_prefix(n)).map_or(title.as_str(), |t| t.trim_start_matches([':', ' ', '：']));
            let col = if past { c.dim } else { c.text };
            r.cut_right(12.0);
            ui.right(&when, r.cut_right(64.0), 12.0, 600, c.dim);
            ui.text(&name, rect(r.x, r.y + 5.0, r.w, 18.0), 13.0, 600, col);
            ui.text(what, rect(r.x, r.y + 23.0, r.w, 16.0), 12.0, 400, c.dim);
            continue;
        }
        ui.text(&when, r.cut_left(62.0), 12.5, 600, c.dim);
        if let Some(k) = own {
            let b = r.cut_right(32.0).center(26.0, 26.0);
            // 잘려 보이는 줄의 단추는 누를 수 없음
            if b.y >= view.y && b.bottom() <= view.bottom() {
                ui.icon_button(b, g::CLOSE, tr("Delete"), Act::EventDelete(*k));
            }
        }
        let w = ui.p.measure(title, 13.0, 400).min(r.w);
        ui.text(title, r, 13.0, 400, if past { c.dim } else { c.text });
        if !place.is_empty() && r.w - w > 60.0 {
            ui.text(place, rect(r.x + w + 10.0, r.y, r.w - w - 18.0, r.h), 12.0, 400, c.faint);
        }
    }
    ui.p.unclip();
    if limit > 0.0 {
        let track = rect(view.right() - 3.0, view.y + 2.0, 3.0, view.h - 4.0);
        let len = (track.h * view.h / (view.h + limit)).max(24.0);
        ui.p.fill(rect(track.x, track.y + (track.h - len) * scroll / limit, 3.0, len), 1.5, c.faint);
        ui.out.wheel = Some((view, limit));
    }
    a.cut_top(8.0);
    let hint = if st.day == today { tr("Add to today: lunch 13:00") } else { tr("Add to this day: lunch 13:00") };
    ui.field(a.cut_top(40.0), Field::Agenda, hint, Some(g::ADD), 13.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::Config;
    use smooth_core::date::Date;
    use smooth_core::ics::Event;
    use smooth_platform::util::SystemLook;

    fn events(day: Date, n: usize) -> Vec<Event> {
        (0..n).map(|i| Event { title: format!("Schedule {i}"), place: String::new(), start: day.at(600 + i as i64 * 30), end: day.at(630 + i as i64 * 30), all_day: false }).collect()
    }

    /// 날을 골라도 일정 수에 따라 달력 패널의 크기가 바뀌지 않는다. 넘치는 일정은 스크롤로 봄
    #[test]
    fn the_calendar_keeps_its_size_as_days_change() {
        let look = SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Config::default(), look);
        let day = Date::new(2026, 5, 14);
        (st.day, st.tab) = (day, Tab::Todo);
        for ctx in [Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 }, Ctx { apps: 10, monitor: 1, w: 700.0, h: 1080.0 }] {
            st.events = events(day, 0);
            let none = size(&st, ctx);
            st.events = events(day, 2);
            let few = size(&st, ctx);
            st.events = events(day, 20);
            let many = size(&st, ctx);
            assert_eq!((few, many), (none, none));
        }
    }
    /// 4·5·6주짜리 달을 오가도 월간 달력의 크기가 같다
    #[test]
    fn every_month_keeps_the_same_calendar_size() {
        let look = SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut cfg = Config::default();
        // 월요일 시작이면 2027년 2월은 4주, 2026년 5월은 5주, 2026년 3월은 6주
        cfg.general.week_starts_monday = true;
        let mut st = State::new(cfg, look);
        st.month = true;
        assert_eq!(weeks(&st, true), MONTH_WEEKS);
        // 2027년 2월은 4주, 2026년 5월은 5주, 2026년 3월은 6주
        let months = [Date::new(2027, 2, 10), Date::new(2026, 5, 10), Date::new(2026, 3, 10)];
        for ctx in [Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 }, Ctx { apps: 10, monitor: 1, w: 700.0, h: 1080.0 }] {
            let sizes: Vec<_> = months
                .iter()
                .map(|d| {
                    st.day = *d;
                    size(&st, ctx)
                })
                .collect();
            assert_eq!(sizes[0], sizes[1]);
            assert_eq!(sizes[1], sizes[2]);
        }
    }
}
