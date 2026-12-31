# 고지

StellaDesk는 Windows 11용 셸인 **Smooth**를 수정한 프로그램입니다.

- 원저작물: Smooth, 저작권 © Smooth 기여자, <https://github.com/fursonek/smooth>
- 가져온 시점: 버전 0.6.0, 커밋 `f8599a8`, 2026-12-28
- 원저작물의 라이선스: GNU General Public License 버전 3(`GPL-3.0-only`)입니다. `motion`, `shapes`, `compose` 크레이트는
  사용하는 쪽이 MIT와 Apache-2.0 중에서 고를 수 있습니다.

StellaDesk 전체는 GNU General Public License 버전 3으로 배포합니다. 전문은 [LICENSE](LICENSE)에 있습니다.
어떠한 보증도 없습니다. Smooth의 커밋 이력을 이 저장소에 그대로 두었으므로 변경마다 누가 했는지 확인할 수 있습니다.

## 변경한 내용

StellaDesk를 위해 2026-12-28부터 다음을 변경했습니다.

- 스텔라이브 멤버와 치지직 채널, 치지직 응답 해석을 추가했습니다(`crates/core/src/stella.rs`). 멤버 로고를 불러오는 코드도
  추가했습니다(`crates/shell/src/stella.rs`). 두 파일은 새로 만든 것입니다.
- 스텔라버블의 `Live` 상태, 스텔라버블에서 펼쳐지는 멤버 목록, 방송 시작 알림, `[stella]` 설정, 시작 버튼의 멤버 로고와 거기서 뽑는 강조 색상을 추가했습니다.
  `config.rs`, `state.rs`, `app.rs`, `jobs.rs`, `icons.rs`, `ui.rs`, `acts.rs`, `overlay.rs`와 뷰 `bar.rs`, `widgets.rs`, `settings.rs`, `menu.rs`, `mod.rs`를 고쳤습니다.
- StelLight가 공개한 일정에서 멤버별 오늘 일정을 읽어 스텔라버블과 멤버 목록에 표시합니다.
- 작업 표시줄의 기본 구성을 앱, 스텔라버블, 시계와 상태의 세 스텔아일랜드로 바꿨습니다. 시작 메뉴는 앱 스텔아일랜드에서 펼쳐집니다.
- 설정에 스텔라이브 페이지를 추가하고 사이드바를 묶음으로 나눴습니다. 작업 표시줄의 앱을 눌러도 설정 창이 닫히지 않게 했습니다.
- AI 사용량 한도 스텔아일랜드와 그 설정, 한도를 읽는 코드, Claude Code 상태 줄 연결, T3 Code 에이전트 알림 설정을 뺐습니다.
  에이전트 상태를 스텔라버블에 보여 주는 코드와 `core/usage.rs`는 남아 있지만 쓰이지 않습니다.
- 2026-12-29: GitHub 기여 표시(스텔아일랜드, 설정, 읽는 코드)를 뺐습니다. 날씨의 기본 도시를 서울로 정했습니다.
- 2026-12-29: 방송 중에 음악을 따로 보여 주는 `Music` 스텔아일랜드, 처음 실행 화면의 언어·멤버 단계, 설치된 글꼴 목록, 긴 메뉴의 스크롤,
  사용자가 고친 언어 파일(`lang\ko.txt`)을 얹는 기능을 추가했습니다. 직접 넣는 멤버 로고(`logos` 폴더)는 뺐습니다.
- 2026-12-29: 프로그램 아이콘과 시작 버튼의 기본 표식을 StellaDesk 로고(`crates/shell/res/logo.png`, `stelladesk.ico`)로 바꾸고
  Smooth의 아이콘 파일을 뺐습니다. 로고는 저장소 소유자가 제공한 것입니다.
- 2026-12-29: 시작 버튼에 고른 멤버의 상징 로고를 놓습니다. 그림 14개를 `crates/shell/res/emblems`에 넣어 실행 파일에 포함했습니다.
- 2026-12-30: 멤버 사진을 치지직 채널 그림 대신 스텔라리움의 상반신 프로필로 바꾸고, 그림 14개를 `crates/shell/res/profiles`에 넣어 실행 파일에 포함했습니다.
  Windows 점프 목록을 읽는 코드(`core/jump.rs`, `platform/jump.rs`)를 추가했습니다.
- 2026-12-30: 설치 프로그램의 화면을 꾸몄습니다. 그림은 `installer/art.py`가 로고에서 만들어 `installer/art`에 넣습니다.
- 2026-12-30: 설치 화면을 Inno Setup의 기본 화면 대신 직접 그린 화면으로 바꿨습니다. 작업 표시줄에서 앱을 가리는 기능을 없앴고, 오픈 소스 라이선스 보기(`crates/shell/res/licenses.txt`)를 넣었습니다.
  그림 속 이름은 Geist와 Paperlogy(둘 다 SIL Open Font License) 글꼴로 그렸고, 글꼴 파일은 저장소에 넣지 않았습니다.
- 2026-12-29: 캘린더가 .ics 주소 대신 StelLight의 스텔라이브 일정과 Windows 캘린더(`platform/calendar.rs`)를 읽습니다.
- 프로그램 이름을 Smooth에서 StellaDesk로 바꿨습니다. 표시되는 이름, `stelladesk.exe`, 폴더, 레지스트리 항목, 창 클래스,
  환경 변수가 해당하며, 두 프로그램을 함께 설치할 수 있습니다. 크레이트 이름은 그대로입니다.
- 새 버전을 `fursonek/smooth`가 아니라 `tabiluv/stella_desk`에서 찾습니다.
- 번역을 한국어, 일본어, 영어만 남기고 나머지 13개를 뺐습니다. 고르지 않으면 한국어가 기본입니다. 멤버에 영어·일본어 이름을 추가했습니다.
- 홍보 영상 소스, README의 그림, Smooth의 Discord 서버에 배포를 알리던 스크립트를 뺐습니다. README를 새로 썼습니다.
  Smooth의 변경 이력은 [docs/SMOOTH_CHANGELOG.md](docs/SMOOTH_CHANGELOG.md)로 옮겼습니다.

## 라이선스가 적용되지 않는 것

스텔라이브, 멤버의 이름, 로고와 그림에 대한 권리는 각 권리자에게 있습니다. 이 저장소에는 멤버의 상징 로고 14개(`crates/shell/res/emblems`)와
상반신 프로필 14개(`crates/shell/res/profiles`)가 들어 있습니다. 이 그림은 GPL의 대상이 아니며, 위 라이선스는 이에 대해 아무것도 허락하지 않습니다. 권리자가 요청하면 뺍니다. StellaDesk는 팬 프로젝트이며 스텔라이브나 네이버와 관련이 없고 승인도 받지 않았습니다.
