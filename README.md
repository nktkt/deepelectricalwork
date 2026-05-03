# deepelectricalwork

A terminal UI assistant for **Japanese electrical work** — looks up statutes
via the **e-Gov 法令API**, explains them with **DeepSeek**, and bundles a
calculator, inspection checklists, a cross-law search and a discipline
("field") picker.

Written in Rust with `ratatui` + `tokio`.

```
┌─ 法令 ──┐┌─ トピック ──────────┐┌─ 解説 ──────────────────────┐
│ ▶ 電気… ││ [資格] 第二種電気…    ││ ## 適用範囲                  │
│   電気… ││ [資格] 第一種電気…    ││ - **電気工作物**: 発電・変電…│
│   電気… ││ [施工] 接地工事の種類 ││ ## 押さえるべき条文          │
│   電気… ││ [施工] 絶縁抵抗の…   ││ - 第39条 (技術基準への適合)  │
│   電気… ││ [検査] 竣工検査の手順 ││ - 第42条 (保安規程)          │
└────────┘└─────────────────────┘├─ 質問 ──────────────────────┤
                                  │ ▏                            │
                                  └──────────────────────────────┘
 deepelectricalwork [deepseek-v4-flash] [ja] [分野:屋内配線] ⠿ thinking…
```

## Features

### Statute lookup
- **e-Gov 法令API v2** client — fetches statute XML by `law_id` and extracts
  per-article body text.
- Built-in catalogue: 電気事業法 / 電気工事士法 / 電気工事業法 /
  電気用品安全法 / 電気設備技術基準.
- **Local snapshot cache** — every fetch is stored as JSON; subsequent fetches
  diff against the previous snapshot per article (added / removed / modified).
- **Diff overlay (`D`)** — view exactly which articles changed between
  fetches, with before/after bodies.

### DeepSeek integration
- Streams `/chat/completions` with the OpenAI-compatible API.
- Detects `reasoning_content` deltas separately so you see a "thinking" spinner
  before the first answer token streams.
- Multi-turn follow-ups in the question pane (`f` to focus).
- Markdown export of the current conversation (`Y`).
- **Outline drill-down (`o`)** — extract every `## heading` and `第N条`
  reference from the current answer; pick one and the tool either sends a
  follow-up "elaborate on that section" or loads the article from cache.

### On-site tooling
- **Calculator overlay (`x`)** — large, two-column workspace:
  - Voltage drop (single 2-wire / single 3-wire / three 3-wire, with cosφ).
  - Reverse-solve for the minimum cross-section that meets a given allowed
    drop %.
  - Load current from kW (phase + cosφ aware).
  - Power-factor correction capacitor sizing (kvar).
  - Recommended molded-case breaker (1.25× rule, JIS frame sizes).
  - 600 V CV cable ampacity lookup.
  - Three-phase short-circuit current (`Is = (100/%Z)·In`).
  - Earth-resistance class A/B/C/D limits.
- **Quick reference card (`r`)** — tables for insulation resistance, earth
  resistance classes, ampacity, PSE categories, qualification scope, ELCB
  installation duty, branch-circuit defaults.
- **Inspection checklists (`K`)** — three templates (commissioning for
  general / private installations, annual periodic inspection); state is
  persisted; press `R` to send the current state to DeepSeek for a review of
  unchecked items, prioritised actions, and statutory references.
- **Cross-law full-text search (`S`)** — scans every cached law and returns
  per-article hits with snippets.

### Discoverability
- **Field picker (`F`)** with **search aid** — 13 pre-defined disciplines
  (資格・登録 / 屋内配線工事 / 接地工事 / 高圧・自家用 / 検査・試験 /
  電気用品安全 / 安全・緊急対応 / 再生可能エネルギー設備 …). Type free text
  ("コンセント", "メガー", "PSE", "太陽光") and the tool scores fields by
  name / alias / keyword / description and reorders them. Selecting a field
  filters the topic list to that discipline and jumps the law cursor to the
  first related statute.
- **Filter (`/`)** — substring filter for the focused law / topic list.

### UX
- Banner + language picker on first run (Japanese / English; persisted).
- Markdown rendering with header styling, bold/italic, code spans, and
  table-row → bullet conversion (Markdown tables render badly in a TUI, so
  `| a | b | c |` rows are turned into `• a ／ b ／ c`).
- **Clipboard paste (`Ctrl+V`)** in the question pane (via `arboard`).
- Status bar shows the current model, language, active field filter, and a
  diff-detected badge.

## Build

Requires Rust ≥ 1.75.

```bash
cargo build --release
```

Install globally:

```bash
cargo install --path .
# binary lands at ~/.cargo/bin/deepelectricalwork
```

## Configuration

Get a DeepSeek API key from <https://platform.deepseek.com>. Then either:

**Project-local `.env`**:

```bash
cp .env.example .env
$EDITOR .env  # paste your sk-... key
```

**User-global `~/.config/deepelectricalwork/.env`** (recommended for global
installs):

```bash
mkdir -p ~/.config/deepelectricalwork
chmod 700 ~/.config/deepelectricalwork
cat > ~/.config/deepelectricalwork/.env <<'EOF'
DEEPSEEK_API_KEY=sk-your-key-here
DEEPSEEK_MODEL=deepseek-v4-flash
EOF
chmod 600 ~/.config/deepelectricalwork/.env
```

The model and language are also persisted at runtime to `model.txt` and
`lang.txt` in the same directory; pick them with `m` / `l` and they stick.

## Run

```bash
deepelectricalwork
```

Press `?` at any time for the in-app key reference.

## Keys

### Navigation
| Key | Action |
|---|---|
| `Tab` | Cycle pane (laws → topics → content → question) |
| `↑` `↓` | List selection / content scroll (×3) |
| `PgUp` `PgDn` | Fast scroll (×25) |
| `Home` `End` | Jump content to top / bottom |
| `f` | Focus the question pane |
| `Esc` | Defocus question / close overlay / cancel filter |

### Actions
| Key | Action |
|---|---|
| `Enter` (list) | Generate explanation |
| `Enter` (question) | Send follow-up |
| `Ctrl+V` (question) | Paste from clipboard |
| `c` | Clear the current chat (auto-saves first) |
| `Y` | Export current conversation as Markdown |
| `q` / `Ctrl-C` | Quit |

### Overlays
| Key | Overlay |
|---|---|
| `?` | Help |
| `m` | Model picker (`deepseek-v4-flash` / `deepseek-v4-pro`) |
| `l` | Toggle language (Japanese / English) |
| `H` | Conversation history browser |
| `r` | Quick-reference card |
| `x` | Electrical calculator |
| `D` | Law-revision diff (after re-fetching a previously cached law) |
| `S` | Cross-law search |
| `K` | Inspection checklist (`Space` toggle, `n` note, `R` AI review) |
| `F` | Field/discipline picker (with search aid) |
| `C` | Clear active field filter |
| `o` | Answer outline (drill into headings or `第N条` references) |
| `/` | Filter the focused list |

## Persistence layout

```
~/.config/deepelectricalwork/
├── .env                       # API key (chmod 600)
├── model.txt                  # last selected DeepSeek model
├── lang.txt                   # ja / en
├── cache/<law_id>.json        # per-article snapshot of a fetched law
├── checklists/<key>.json      # checklist state per template
└── history/<id>.json          # one conversation per file
```

## Architecture

```
src/
├── main.rs        # tokio::select event loop, key dispatch, screen state
├── app.rs         # all in-memory state (overlays, filters, calc, checklist…)
├── ui.rs          # ratatui rendering for every screen + overlay
├── deepseek.rs    # SSE streaming client (content + reasoning_content deltas)
├── egov.rs        # e-Gov v2 client + a small XML article extractor
├── cache.rs       # per-article snapshot persistence + diff
├── search.rs      # cross-law substring search over the cache
├── checklist.rs   # commissioning / inspection templates + state + AI prompt
├── calc.rs        # voltage drop / ampacity / breaker / Isc / pf correction
├── fields.rs      # 13 pre-defined disciplines + search-aid scorer
├── outline.rs     # ## / ### / 第N条 anchor extractor
├── reference.rs   # static quick-reference tables
├── markdown.rs    # tiny Markdown → ratatui Lines renderer
├── prompt.rs      # system / user prompt construction
├── i18n.rs        # ja/en strings
├── config.rs      # config dir, model.txt, lang.txt, conversation history
└── time.rs        # UTC date/time formatter (no chrono)
```

## Notes

- The e-Gov 法令API is provided by the Japanese Digital Agency. Statutes
  themselves are explicitly excluded from copyright in Japan
  (著作権法 第13条1号), so caching them locally for personal reference is
  fine.
- The reference tables and inspection-checklist items summarise standard
  Japanese electrical-work practice (電技省令・電技解釈・内線規程) in the
  author's own wording. They are educational defaults, not authoritative —
  on-site decisions must be made by a qualified electrician (電気工事士) /
  chief technician (電気主任技術者) referring to the current statutes,
  ministerial ordinances, JIS, and the 内線規程.
- This program is unaffiliated with DeepSeek and unaffiliated with the
  Japanese Digital Agency.

## License

MIT
