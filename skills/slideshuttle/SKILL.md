---
name: slideshuttle
description: "当用户要求制作 PPT、PowerPoint、幻灯片或演示文稿时，应调用此技能，使用 SlideShuttle 完成。用静态优先、零累赘动效、艺术指导驱动的原生 Rust 引擎把材料做成杂志级演示稿（默认交付紧凑 .qppt，按需导出原生可编辑 .pptx / .pdf / .png）；也适用于重写故事线、视觉精修或导入外部 PPTX 安全改稿。"
---

# SlideShuttle：艺术指导驱动的演示稿创作

好的演示稿是**讲者身后的视觉论证**——靠构图、层级和视觉证据说话，而不是靠满屏文字或飞来飞去的动效。

按顺序做好四层，后一层弥补不了前一层：
1. **论证**：全稿回答一个核心问题，每页标题是一个带数字/方向的论断，只读标题就能复述完整故事。
2. **节奏**：每页选定明确的视觉载体（引导型图表、三线商业表、SVG 结构图、大数字、图文分屏），禁止连续两页同构图，禁止连续三页纯文字。
3. **系统**：从 12 套场景化美学主题中选定 1 套（表面层次 + 唯一主强调色 + 中英混排字体阶梯），全稿共享网格与标题锚点。
4. **克制**：**静态优先，默认零动效**；用构图层级引导视线，用连续分页代替繁琐点击动画。

## 硬红线（1280×720）

标 ✓ 的项由 `scripts/build.py --strict-design` 自动审计，其余通过读渲染图判定：

| 维度 | 标准 |
|---|---|
| 动效 ✓ | **默认零 `<Animate>`、零 `transition`**。需要分步揭示时拆成连续静态页。仅当用户明确要求动画时才传 `--allow-motion`，且只允许 `appear` / `fade-in`（单页 ≤ 2 次点击）；**严禁** `fly-in`、`wipe-in`、`zoom-in`、`spin`、`teeter`、`motion-path` |
| 字号 ✓ | 主角 56–240px；标题 40–52px；正文 20–26px（**≥ 20px**）；注释/来源/表格 16–18px（**≥ 16px**）；48px 以下阅读字号 **≤ 5 级** |
| 字数 ✓ | 单页可见文字 60–150 字（**上限 220 字**）；单个文本框 1–3 行短语（**≤ 7 行**）；解释和口径放 `<Notes>` |
| 排版 ✓ | 多行行长 **≤ 32em**；行高 40px 以下 ≥ 1.25×、40–72px ≥ 1.05×；文字对比度 **≥ 4.5:1**（大字 ≥ 3:1）；内容页标题固定同一锚点且统一 `id="title"` |
| 结构 ✓ | 单页渲染节点 **≤ 26**；留白率 ≥ 40% 且成块有意安排；外边距 48–64px；不加用户没要求的页码、页脚、水印 |
| 颜色 ✓ | 页面 UI 黑白灰表面体系之外只用 **1 个主强调色**（UI 饱和色相 ≤ 2）；数据图表按语义选配单点聚焦 / 正负语义 / 顺序 / ≤4 色低冲突分类色板 |
| 视觉节奏 | 禁止连续 2 页完全相同的分栏版式；禁止连续 3 页无视觉载体（图表/表格/SVG 图/图标/图片） |

放不下时依次处理：**删词改短语 → 把解释移进 `<Notes>` → 调空间或拆页；绝不缩小字号。**

## 五步产出流程

### Step 0 · 环境就绪
先检查或自动拉取 CLI 与中英混排字体（`IBM Plex Sans/Serif/Mono` + `Noto Sans CJK SC`）：
```bash
python3 scripts/build.py --doctor --bootstrap
```
从输出的 `fontFamilies` 确认当前可用字体组合，再在 `deck.xml` / `design.xml` 中引用。

### Step 1 · 简报与视觉节奏表（`brief.md`）
先读 [references/design.md](references/design.md)，在工程目录写 `brief.md`：
- 写清场合、受众与地区格式、要做的决定、一句话结论、故事线（金字塔 / SCQA）。
- 写出完整**页面与视觉节奏表**：每页标明 `id`、`type`、**论断型标题**、**视觉主角载体**（Chart / Table / Diagram / Hero KPI / Photo Split / Turn）、底色极性与密度。
- **只读标题能复述完整论证，且节奏有疏密和载体变化后，再动 XML。**

### Step 2 · 视觉定调与素材准备（`deck.xml` + `design.xml` + `media/`）
- 读 [references/themes.md](references/themes.md)，从 4 大视觉家族 **12 套主题方案** 中选定 1 套（商业战略 / 科技 AI / 财经研究 / 品牌创意）并确定对应图表色阶，写出 `design.xml`。
- 若页面适合配真实摄影、产品截图或场景图，先读 [references/media.md](references/media.md)：**优先扫描用户本地素材；若缺少配图，主动调用你自身的联网搜索 / 浏览器 / 生图工具去找无水印、高分辨率且方向与色调匹配的图**，再用 `scripts/media.py` 规范化落盘到 `deck/media/`（自动校验 PNG/JPEG、转换格式、检查分辨率与记录署名）：
  ```bash
  python3 scripts/media.py add /path/to/local_asset_or_dir --out deck/media
  python3 scripts/media.py fetch "<你搜到的直链 URL>" --out deck/media --name hero --attribution "..."
  python3 scripts/media.py inspect deck/media
  ```
- 工程目录固定为多文件结构：
```text
deck/
  brief.md        # 简报与视觉节奏表
  deck.xml        # 尺寸、字体列表、<Library src="design.xml"/>、<Slide src>（不写 transition）
  design.xml      # Token / Style / Component
  media/          # 本地或自主搜到的 PNG/JPEG 与 CREDITS.md
  pages/01-cover.xml …
```

### Step 3 · 视觉与图表优先的页面制作
参考三份核心参考手册编写各页：
- **引导型数据图表** → 必读 [references/charts.md](references/charts.md)：用**灰底单柱高亮**（`colors="var(--contrast) ... var(--accent)"`）、**目标虚线参考线**（`target` / `target-label`）、去噪直标（`grid="false" data-labels="value"`）、排序横向条形图、半透明面积图、环形图居中大数字等主动引导观众视线。
- **高级布局与图文配方** → 读 [references/patterns.md](references/patterns.md) 与 [references/media.md](references/media.md)：优先用原生图表、三线极简商业表、SVG 结构图、全出血暗幕图文或产品截图框证明标题。
- **语法速查** → 遇语法细节查 [references/syntax.md](references/syntax.md)。Text 不写固定 `height`，主体用 `class="body"` 吃满剩余画布。

### Step 4 · 自动审计与构建（`v1`）
```bash
# 默认单文件交付紧凑 .qppt（字体自动子集化）
python3 scripts/build.py deck/deck.xml --out out/v1 --bootstrap --strict-design

# 仅当用户明确要求 PPTX / PDF 时追加 --export
python3 scripts/build.py deck/deck.xml --out out/v1 --bootstrap --strict-design --export pptx --export pdf
```
产物默认将最终交付文件放在 `out/v1/deliverables/presentation.qppt`（以及显式请求的 `.pptx`/`.pdf`），同时生成 `preview/slide-*.png`、`contact-sheet.png`、`outline.md` 和 `build.json`（含 `diagnostics`、`designAudit` 与 `rhythm`）。所有错误和警告清零。

### Step 5 · 视觉总监评审与强制精修（`v1 → v2`）
按 [references/review.md](references/review.md) 执行评审（在支持子 Agent 的环境中，可委派 `slide-critic` 独立评审）：
1. 读 `outline.md` 做标题测试与视觉载体分布检查。
2. 读 `contact-sheet.png` 看全局焦点、底色节奏与构图多样性。
3. 逐页看 `preview/slide-*.png` 原图，挑出构图重心、留白、图表/表格精致度、断行和表面层次问题。
4. 至少完成一轮专门的**视觉精修**并构建到新目录（`out/v2`），再次看图确认后再交付。

## 边界
- 不悄悄改动事实和数字；示例/估算数据只在 `brief.md` 和 `<Notes>` 中标明，不写页面免责声明。
- 没在真实 PowerPoint / WPS 中打开验证，不声称已通过 Office 验收。
- 修改外部导入的 `.pptx` 时，必须保留 `.slide-shuttle/` 基线与 `losses.json`，走 `diff` / `--accept` 流程（见 [references/syntax.md](references/syntax.md) 第 3 节）。
