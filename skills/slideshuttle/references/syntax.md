# 语法速查

写源稿遇到语法问题时查这里。完整语法以仓库 `docs/LANGUAGE.md` 为准；美学主题见 [themes.md](themes.md)，布局配方见 [patterns.md](patterns.md)，数字红线见 `SKILL.md`。

## 1. 多文件工程入口模板（默认零动效）

`deck.xml`（只放尺寸、字体列表、`<Library src>` 和 `<Slide src>`；**不要加 `transition`**）：
```xml
<Deck title="演示标题" width="1280px" height="720px" font-family="'IBM Plex Sans', 'Noto Sans CJK SC'">
  <Library src="design.xml"/>
  <Slide src="pages/01-cover.xml"/>
  <Slide src="pages/02-summary.xml"/>
</Deck>
```

> 离线仅提供 `Noto Sans CJK SC` 时，将 `font-family` 写为 `Noto Sans CJK SC`。

---

## 2. 高频语法与防错规则

| 能力 | 正确写法与约束 |
|---|---|
| **布局与剩余空间** | `Box` 默认 `display:block`（border-box）；支持 Flex 与显式 Grid（`grid-template-columns: 8fr 4fr`）。占满剩余宽度写 `flex-grow:1;flex-basis:0;min-width:0`，纵向占满剩余高度写 `flex-grow:1;flex-basis:0;min-height:0`（**不支持 `flex:1` 简写**）。`justify-content` 支持 flex-start / center / flex-end / space-between，`align-items` 支持 start / center / end / stretch；不支持 `align-content`。 |
| **文字尺寸** | Text 省略 `height` 时按实际行数测量（默认推荐写法）。只有固定占位时才写 `height`，且必须容纳全部行数。 |
| **字体与字形安全** | 支持最多 4 个字体的回退列表，如 `font-family:'IBM Plex Sans', 'Noto Sans CJK SC'`（列表中每个字体都必须已通过 `--font` 或 `<Font>` 提供）。常规 400 / 粗体 700 必须真实存在，**不支持斜体或伪粗体合成**。上下标用 `<Span style="vertical-align:sub">1</Span>` / `super`，**切勿用 `₁`、`₂`、`✗`、`►` 等生僻 Unicode 字符**（用 `✓` / `×` / `→` 或 `Icon`/`Shape`）。 |
| **富文本与列表** | `Text` 内要么只放行内内容（文本、`Span`、`A`、`br`），要么只放 `<P>` / `<List><Item>...</Item></List>`，**行内与块级不能混放**。XML 中 `<`、`>`、`&` 必须转义。 |
| **图标 (Icon)** | `python3 scripts/icons.py --list 关键词` 查找，再用 `python3 scripts/icons.py zap layers --out deck/icons` 复制；XML 写 `<Icon id="ic" src="icons/zap.svg" style="width:28px;height:28px;color:var(--accent)"/>`。 |
| **矢量图形与连线** | `Shape` 支持 187 种 OOXML 预设（`rect`, `ellipse`, `triangle`, `rightArrow`, `line` 等，见 `slide-shuttle shapes`）；带箭头连线写 `shape="line" style="width:40px;height:0px;border:2px solid var(--accent);marker-end:arrow"`。`Path` 支持完整 SVG `d` 语法与 `viewBox="100 100"`。 |
| **图片与素材 (Image)** | 支持 PNG/JPEG，`object-fit: cover / contain / fill`，支持 `border-radius`（`50%` 圆形）或 `shape="hexagon"` 裁切与 `box-shadow`。先盘点本地素材或用 Agent 自身搜索/生图工具找图，再用 `python3 scripts/media.py add/fetch/inspect` 规范化落盘到 `deck/media/`（见 [media.md](media.md)）。 |
| **图表 (Chart)** | `type="bar|line|area|pie|doughnut|scatter"`（横向条形图加 `orient="horizontal"`）；`<Labels>A\|B\|C</Labels>` 竖线分隔，`<Series name="...">10 20 30</Series>` 空格分隔。支持 `color="var(--accent)"`，**柱状图与饼/环形图支持 `colors="var(--contrast) ... var(--accent)"` 逐柱聚焦着色**；支持目标虚线 `target="60" target-label="目标 60%" target-color="var(--accent)"`；半透明面积图（`#1D4ED828`）自动绘制不透明顶边线；支持 `data-labels="value"`、`markers="true"`、`smooth="true"`、`grid="false"`、`format="0&quot;%&quot;"`（详见 [charts.md](charts.md)）。 |
| **表格 (Table)** | `<Table columns="1.2 3 2" style="border:0 solid #000;...">` 去掉默认全框竖线，再给 `<Row style="border-bottom:1px solid #DDD7CB">` 加极细水平线。单元格支持 `colspan` / `rowspan`、`background`、`padding`、`vertical-align`。 |
| **组件参数** | `Use` 参数是纯文本替换 `${name}`；参数里的 `&lt;br/&gt;` 会原样显示字面量，换行靠容器自然折行或拆成两个参数。 |
| **组合与动效（仅显式要求）** | `<Group>` 导出为一层原生组合（不支持嵌套 Group 或组级 opacity）。**默认不写 `<Animate>` 和 `transition`**；仅当用户明确要求动画时，在 `<Slide>` 末尾写极简 `<Animate target="id" effect="appear|fade-in" trigger="click"/>` 并为 `build.py` 传入 `--allow-motion`。 |

**不支持的 Web 特性**：`calc()`、`rem/em`（仅 `letter-spacing` 支持 `em`）、`repeat()/minmax()`、`flex:1` 简写、容器级 `opacity`、JavaScript。

---

## 3. 窄文本测量与已有 PPTX 安全改稿

- **窄标签测量**（`--style` 为 camelCase JSON）：
  ```bash
  slide-shuttle measure --text '标签文字' --style '{"family":"Noto Sans CJK SC","size":22,"lineHeight":32}' --nowrap --font /path/to/NotoSansCJK-Regular.ttc
  ```
- **已有 PPTX 导入与基线保护**：
  - 导入：`slide-shuttle import original.pptx --out imported --font ...`（生成绝对布局 XML、`losses.json` 与 `.slide-shuttle/base.json`）。
  - 比较差异：`slide-shuttle diff imported/deck.xml --base ... --against external.pptx --font ... --out review.json`。
  - 保留 `.slide-shuttle/` 基线与损失保护，明确授权的有损重建通过 `--accept decisions.json` 记录，不要删旁车绕过检查。
