<div align="center">

<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo/slideshuttle-horizontal-dark.svg">
    <img src="docs/logo/slideshuttle-horizontal.svg" alt="SlideShuttle" width="440">
  </picture>
</h1>

<p align="center">
  <b>为 AI Agent 打造的 Rust 原生演示文稿引擎与艺术指导插件</b><br>
  静态优先 · 零累赘动效 · 原生可编辑对象（<code>.qppt</code> / <code>.pptx</code> / <code>.pdf</code> / <code>.png</code>） · 不依赖浏览器或 Office
</p>

<p align="center">
  <a href="https://github.com/qofeai/SlideShuttle/actions/workflows/ci.yml"><img src="https://github.com/qofeai/SlideShuttle/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Rust-1.92%2B-181C22?style=flat-square&logo=rust&logoColor=white" alt="Rust 1.92+"></a>
  <a href=".claude-plugin/plugin.json"><img src="https://img.shields.io/badge/Claude%20Code-Plugin-B53E1E?style=flat-square" alt="Claude Code Plugin"></a>
  <a href=".codex-plugin/plugin.json"><img src="https://img.shields.io/badge/OpenAI%20Codex-Plugin-1D4ED8?style=flat-square" alt="Codex Plugin"></a>
  <a href="skills/slideshuttle/SKILL.md"><img src="https://img.shields.io/badge/npx%20skills-Ready-0F172A?style=flat-square" alt="npx skills"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-57606A?style=flat-square" alt="License"></a>
</p>

<p align="center">
  <a href="#-一键安装">一键安装</a> ·
  <a href="#-为什么是-slideshuttle">核心理念</a> ·
  <a href="#-五步艺术指导产出流">产出流程</a> ·
  <a href="#-引导型图表12-套配色方案与素材管线">图表与配色</a> ·
  <a href="#-引擎架构与进阶用法">引擎与源码</a> ·
  <a href="docs/QPPT.md">QPPT</a> ·
  <a href="docs/STATUS.md">状态</a>
</p>

<br/>

<img src="docs/images/showcase.png" alt="SlideShuttle 6-slide editorial showcase rendered natively in Rust" width="100%" />

<sub>上方 6 页演示稿及整张展板本身均由 SlideShuttle Rust 引擎原生渲染：零浏览器、零多余动效、中英混排字体（IBM Plex + Noto Sans CJK）、带自动避让基准线的原生折线图与三线商业表。</sub>

</div>

---

## ⚡ 一键安装

本仓库以 [`skills/slideshuttle/`](skills/slideshuttle/SKILL.md) 为单一数据源，同时原生适配 **Vercel `npx skills`**、**Claude Code 插件** 与 **OpenAI Codex 插件**。首次构建时由 [`bootstrap.py`](skills/slideshuttle/scripts/bootstrap.py) 自动拉取并校验对应平台预编译 CLI 与中英混排开源字体（缓存至 `~/.cache/slideshuttle/`），真正开箱即用。

### 方式 1：Vercel `npx skills`（推荐，全 Agent 通用）

```bash
npx skills add qofeai/SlideShuttle
```

### 方式 2：Claude Code 插件

```bash
# 在 Claude Code 中添加市场并安装
/plugin marketplace add qofeai/SlideShuttle
/plugin install slideshuttle@slideshuttle
```

本地开发调试可直接加载仓库根目录：`claude --plugin-dir /path/to/SlideShuttle`

安装后自动获得 **4 个斜杠命令** 与 **1 个独立只读视觉评审 Agent**：

| 命令 / Agent | 作用 |
|---|---|
| `/slideshuttle:create` | 从零开始，按五步艺术指导流将文档/笔记做成完整演示稿（含 `v1 → v2` 视觉精修） |
| `/slideshuttle:polish` | 对已有 SlideShuttle 工程做视觉总监级精修，清理冗余动效与模板味 |
| `/slideshuttle:review` | 调用只读 `slide-critic` 子 Agent 逐页看图挑刺，给出精确 XML 改稿指令 |
| `/slideshuttle:import` | 安全导入外部 `.pptx`，保留 `losses.json` 与 `.slide-shuttle/` 基线保护 |

### 方式 3：OpenAI Codex 插件 / Skill

仓库内置 [`.codex-plugin/plugin.json`](.codex-plugin/plugin.json)、[`.agents/plugins/marketplace.json`](.agents/plugins/marketplace.json) 与 [`skills/slideshuttle/agents/openai.yaml`](skills/slideshuttle/agents/openai.yaml)，既可直接作为 Codex 插件加载，也可通过 `npx skills add qofeai/SlideShuttle` 安装。

---

## 🎯 为什么是 SlideShuttle？

市面上大多数 AI PPT 工具要么用浏览器截屏拼贴（导出后不可编辑），要么塞满“飞入/擦除/逐条点击”的廉价动效和千篇一律的三栏白卡片。SlideShuttle 从引擎到创作工作流彻底重构了这件事：

| 痛点 | 常见 AI PPT 工具 | SlideShuttle |
|---|---|---|
| **交付与可编辑性** | HTML 截图贴进 PPTX，文字图表无法再改 | **同一份静态 XML** 直接输出字体子集化紧凑 `.qppt`，按需导出 PDF、PNG 与**原生可编辑 PPTX**（原生文本框、三线表、内嵌 `.xlsx` 的原生图表） |
| **动效与汇报体验** | 默认满屏 `fly-in` / `wipe-in`，一页点五次鼠标 | **静态优先、默认零动效**；用构图层级和连续分页替代动画，自动审计拦截花哨动效 |
| **版面与图表质感** | 单一黑体 + Excel 默认彩虹图表 + 满屏圆角卡片 | **引导型叙事图表**（逐柱聚焦高亮、虚线目标基准线、半透明面积顶线）+ **12 套配色方案** + 中英混排字体 + 自主搜图与本地素材规范 |
| **质量闭环** | 生成完直接交付，文字溢出和丑排版全靠碰运气 | 编译期布局/溢出校验 + **自动审美与动效审计** + **`slide-critic` 逐页看图精修轮** |
| **运行依赖** | 强依赖 Headless Chrome、Node 或云端 Office 服务 | **纯 Rust 原生内核**（Taffy + COSMIC Text + tiny-skia + krilla），一套核心跑通 CLI 与 WASM |

---

## 🎨 五步艺术指导产出流

```mermaid
flowchart LR
    S0["Step 0 · 环境自举<br/>CLI + 中英混排字体"] --> S1["Step 1 · 简报与节奏<br/>标题测试 + 视觉载体表"]
    S1 --> S2["Step 2 · 视觉定调<br/>12 套主题 + 素材落盘"]
    S2 --> S3["Step 3 · 视觉优先制作<br/>引导型图表 / 三线表 / 图文"]
    S3 --> S4["Step 4 · 硬审计构建<br/>排版 + 对比度 + 动效拦截"]
    S4 --> S5["Step 5 · 视觉总监精修<br/>看图挑刺 → v2 交付"]
```

1. **叙事与节奏先行**（[`references/design.md`](skills/slideshuttle/references/design.md)）：先写 `brief.md` 通过“只读标题测试”，并强制规划每页的视觉载体——**禁止连续两页同构图，禁止连续三页纯文字**。
2. **静态优先、拒绝动效膨胀**：默认 `0` `<Animate>`、`0` `transition`。需要分步揭示时拆成连续静态页，在 `.qppt` / PPTX / PDF / PNG / WASM 中体验 100% 一致。
3. **自动硬审计**（[`scripts/visual_audit.py`](skills/slideshuttle/scripts/visual_audit.py)）：每次构建自动检查字号底线、单页字数、行长（em）、行高比、WCAG 对比度、字号级数、标题锚点，以及未要求的动画和花哨转场。
4. **独立看图精修闭环**（[`references/review.md`](skills/slideshuttle/references/review.md)）：构建产出 `outline.md`、`contact-sheet.png` 与逐页 PNG，由 `slide-critic` 按 6 个审美维度逐页看图并驱动 `v1 → v2` 精修。

---

## 🖌️ 引导型图表、12 套配色方案与素材管线

### 1. 让图表主动“引导视线”（[`charts.md`](skills/slideshuttle/references/charts.md)）
- **灰底单柱聚焦**：柱状图/条形图原生支持逐柱 `colors="var(--contrast) var(--contrast) var(--accent)"`（PNG/PDF 与 PPTX `<c:dPt>` 同步生效），自动把观众目光锁在突破项上。
- **目标 / 基准参考线**：原生支持 `target="60" target-label="目标 60%" target-color="var(--accent)"`，绘制清晰虚线并根据两端数据净空**自动左右避让标注**，PPTX 导出为原位可编辑对象。
- **半透明面积图顶边线 & 环形图居中大数字**：带透明度色值（如 `#1D4ED828`）的面积图自动补绘 2.5px 锐利顶边线；内置 7 套开箱即用的数据叙事图表配方。

### 2. 四大视觉家族 · 12 套配色方案（[`themes.md`](skills/slideshuttle/references/themes.md)）

| 视觉家族 | 内置主题方案 | 适用场景 |
|---|---|---|
| **商业与战略** | `warm-executive`（暖纸赤陶）· `classic-navy`（深海蓝）· `forest-editorial`（杂志松针绿） | 季度复盘、董事会提案、咨询与行业报告 |
| **科技与产品** | `swiss-tech`（瑞士钴蓝）· `linear-dark`（暗黑电光青）· `obsidian-amber`（曜石暖琥珀）· `violet-ai`（现代靛紫） | 技术架构、AI/SaaS 路演、开发者 Keynote |
| **数据与金融** | `ft-salmon`（财经粉纸×金融青）· `data-clean`（纯白数据蓝）· `academic-ink`（学术藏青赭） | 宏观投研、财务经营分析、论文答辩 |
| **品牌与创意** | `nordic-clay`（北欧暖砂陶）· `midnight-editorial`（午夜珊瑚） | 消费品牌发布、设计策略、文化叙事 |

配套提供 **4 类专业图表色阶**（单点聚焦 / 正负语义 / 顺序深浅 / ≤4 色低冲突分类），视觉审计将图表数据色与页面 UI 装饰色分离把关。

### 3. 自主搜图引导与本地素材接入（[`media.md`](skills/slideshuttle/references/media.md) · [`media.py`](skills/slideshuttle/scripts/media.py)）

Skill 内置完整的配图与图文构图规范：**引导 Agent 优先发现用户本地素材，缺失时主动调用自身联网搜索 / 浏览器 / 生图工具寻找无水印、高分辨率且方向匹配的配图**；再通过轻量脚本 [`media.py`](skills/slideshuttle/scripts/media.py) 完成工程沙箱落盘、WebP/HEIC 自动转 PNG/JPEG、分辨率/宽高比校验与署名归档：

```bash
# 安全导入本地图片或整个素材文件夹（自动校验尺寸、转换格式并输出 <Image> 代码）
python3 scripts/media.py add /path/to/screenshot_or_dir --out deck/media

# 将 Agent 自己搜到的直链图片落盘到 deck/media/ 并记录署名到 CREDITS.md
python3 scripts/media.py fetch "<Agent 找到的图片直链>" --out deck/media --name hero --attribution "..."
```

---

## 🚀 30 秒本地体验

```bash
# 1. 自检并按需缓存预编译 CLI 与中英混排字体
python3 skills/slideshuttle/scripts/build.py --doctor --bootstrap

# 2. 编译 6 页示例工程并执行严格审美/动效/密度审计（默认单文件交付紧凑 .qppt）
python3 skills/slideshuttle/scripts/build.py \
  skills/slideshuttle/assets/starter/deck.xml \
  --out /tmp/slideshuttle-demo \
  --bootstrap --strict-design

# 若需要同时产出可编辑 PPTX 和 PDF，加上 --export 即可
python3 skills/slideshuttle/scripts/build.py \
  skills/slideshuttle/assets/starter/deck.xml \
  --out /tmp/slideshuttle-demo-all \
  --bootstrap --strict-design --export pptx --export pdf
```

输出目录生成 `deliverables/presentation.qppt`（字体自动子集化，体积小巧），以及评审产物 `preview/slide-*.png`、`contact-sheet.png`、`outline.md`、`index.html` 与 `build.json`（含 `diagnostics`、`designAudit` 与视觉节奏 `rhythm`）。

---

## 📐 语言一眼看懂

SlideShuttle 使用静态、严格校验的多文件 XML 工程，支持 `Box`、`Group`、`Text`/`Span`/`List`、`Image`、`Icon`（Lucide）、`Shape`（187 种 OOXML 预设）、`Path`（完整 SVG 路径）、`Table`、`Chart` 与 `Token`/`Style`/`Component`。完整规范见 [`docs/LANGUAGE.md`](docs/LANGUAGE.md)。

```xml
<!-- deck.xml -->
<Deck title="季度复盘" width="1280px" height="720px" font-family="'IBM Plex Sans', 'Noto Sans CJK SC'">
  <Library src="design.xml"/>
  <Slide src="pages/01-cover.xml"/>
  <Slide src="pages/02-evidence.xml"/>
</Deck>
```

```xml
<!-- pages/02-evidence.xml -->
<Slide id="evidence" type="content" background="#F6F3EC">
  <Box id="frame" class="page">
    <Text id="title" class="title">第 4 周起，会员与非会员的复购差距持续拉开</Text>
    <Box id="grid" class="body" style="display:grid;grid-template-columns:8fr 4fr;gap:48px">
      <Box id="chart-card" style="background:var(--surface);border-radius:12px;padding:24px 28px;display:flex;flex-direction:column">
        <Chart id="chart" type="line" class="chart" legend="top" markers="true"
               min="0" max="50" step="10" format="0&quot;%&quot;"
               target="40" target-label="盈亏平衡线 40%" target-color="var(--muted)"
               style="flex-grow:1;flex-basis:0;min-height:0">
          <Labels>第 1 周|第 2 周|第 3 周|第 4 周|第 5 周|第 6 周|第 7 周|第 8 周</Labels>
          <Series name="会员">16 18 20 26 32 37 42 46</Series>
          <Series name="非会员">15 17 18 19 20 21 21 22</Series>
        </Chart>
      </Box>
      <Box id="reading" style="display:flex;flex-direction:column;justify-content:flex-end;gap:18px">
        <Text id="gap" class="figure" style="color:var(--accent)">+24<Span style="font-size:26px"> pp</Span></Text>
        <Text id="note" class="text">前三周几乎重合，第 4 周起持续拉开。</Text>
      </Box>
    </Box>
  </Box>
</Slide>
```

---

## 🏗️ 引擎架构与进阶用法

| 模块 / 路径 | 职责 |
|---|---|
| `crates/slide-shuttle-core` | XML 解析、Taffy 布局、COSMIC Text 整形、tiny-skia PNG / krilla PDF 绘制、原生 OOXML 导出、受限导入与三路比较 |
| `crates/slide-shuttle-cli` | `slide-shuttle` 命令行：pack（内置 HarfBuzz 字体子集化）/ unpack / check / measure / render / export / import / inspect / diff / shapes |
| `crates/slide-shuttle-wasm` | 浏览器与 Node.js WASM 引擎（`Engine` / `CompiledDeck`），Web Worker 离线渲染与点击步进放映 |
| `.claude-plugin/` · `.codex-plugin/` · `skills/` | 三端插件清单、斜杠命令、`slide-critic` Agent、主题与图表/图文配方、零配置自举与审美审计 |

<details>
<summary><strong>从源码构建 CLI（Rust 1.92+）</strong></summary>

源码构建 CLI 的字体打包使用内置 HarfBuzz，需要 C++ 编译器与 `libclang`（Ubuntu：`sudo apt-get install -y g++ libclang-dev`）；已构建的二进制不依赖系统 HarfBuzz 或 Python 工具。

```bash
cargo build --release -p slide-shuttle-cli --locked
python3 tools/fetch_fonts.py

target/release/slide-shuttle pack examples/project --out examples/output/demo.qppt \
  --font examples/fonts/NotoSansCJK-Regular.ttc \
  --font examples/fonts/NotoSansCJK-Bold.ttc

target/release/slide-shuttle check examples/output/demo.qppt
target/release/slide-shuttle render examples/output/demo.qppt --out examples/output/preview --pdf
target/release/slide-shuttle export examples/output/demo.qppt --out examples/output/demo.pptx
target/release/slide-shuttle unpack examples/output/demo.qppt --out examples/output/editable
```

核心库不扫描系统字体；`.qppt` 封装内嵌子集化字体与图片，打开渲染无需重复传 `--font`。

</details>

<details>
<summary><strong>导入外部 PPTX 与基线保护改稿</strong></summary>

```bash
slide-shuttle inspect original.pptx
slide-shuttle import original.pptx --out imported --font fonts/regular.ttf --font fonts/bold.ttf
slide-shuttle check imported/deck.xml --font fonts/regular.ttf --font fonts/bold.ttf

# 与外部编辑副本三路比较（基线 B / 外部稿 E / 计划输出 P）
slide-shuttle diff imported/deck.xml --base BASELINE.json --against externally-edited.pptx \
  --font fonts/regular.ttf --font fonts/bold.ttf --out review.json
```

导入生成绝对布局 XML、图片、`losses.json` 和私有旁车 `.slide-shuttle/base.json`。未采纳的外部修改、真实冲突与未重建损失默认阻断导出；明确授权的有损重建需通过 `--accept decisions.json` 绑定当前 `diffId` 逐项记录。详见 [`docs/OOXML-IMPORT.md`](docs/OOXML-IMPORT.md)。

</details>

<details>
<summary><strong>启动本地 WASM 浏览器预览器</strong></summary>

```bash
rustup target add wasm32-unknown-unknown
cargo build -p slide-shuttle-wasm --target wasm32-unknown-unknown --release
cargo install wasm-bindgen-cli --version 0.2.130 --locked
wasm-bindgen --target web --out-dir examples/output/wasm \
  target/wasm32-unknown-unknown/release/slide_shuttle_wasm.wasm

python3 tools/fetch_fonts.py
python3 -m http.server 8088 --bind 127.0.0.1 --directory examples
# 浏览器访问 http://localhost:8088/wasm-preview.html
```

支持直接打开 `.qppt`、多文件工程目录或外部 `.pptx` 导入预览，支持翻页、源码实时重编译与 PDF/PPTX/PNG 导出。详见 [`docs/RENDERING.md`](docs/RENDERING.md)。

</details>

<details>
<summary><strong>完整测试与质量验证命令</strong></summary>

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo check -p slide-shuttle-core -p slide-shuttle-wasm --target wasm32-unknown-unknown --locked
python3 tools/compact_qppt_smoke.py --cli target/debug/slide-shuttle \
  --font examples/fonts/NotoSansCJK-Regular.ttc \
  --font examples/fonts/NotoSansCJK-Bold.ttc
node --test tools/*.test.mjs
python3 -m unittest discover -s benchmarks -p 'test_*.py'
```

</details>

---

## 📋 诚实边界与文档

- **原生预览 ≠ Office 像素保证**：PNG/PDF 使用同一套整形与布局引擎逐字渲染，PDF 嵌入子集字体；PPTX 保留原生文本、表格与内嵌 `.xlsx` 图表，但仅引用字体名，PowerPoint / WPS 会使用各自排版引擎，且尚未通过真实 Windows PowerPoint / WPS 验收。
- **有限外部 PPTX 往返**：不承诺任意复杂外部 `.pptx` 无损往返，不支持读取 Kimi 的 PPTD 格式。
- 文档索引：[`LANGUAGE.md`](docs/LANGUAGE.md) · [`QPPT.md`](docs/QPPT.md) · [`SHAPES.md`](docs/SHAPES.md) · [`RENDERING.md`](docs/RENDERING.md) · [`OOXML-IMPORT.md`](docs/OOXML-IMPORT.md) · [`STATUS.md`](docs/STATUS.md) · [`AUDIT-2026-11-03.md`](docs/AUDIT-2026-11-03.md) · [`BENCHMARK-2026-11-02.md`](docs/BENCHMARK-2026-11-02.md) · [`docs/logo/`](docs/logo/README.md)。

---

## 📄 License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
