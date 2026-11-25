# 视觉总监评审与精修协议（Art Director Review）

编译通过只说明没有语法和溢出报错，**绝不代表好看**。交付前必须清零 `diagnostics` 与 `designAudit`，并且按以下协议亲眼看图（或调用 `slide-critic` 子 Agent 独立挑刺），完成至少一轮 `v1 → v2` 视觉精修。

---

## 1. 全局把关（先看森林）

1. **读 `outline.md`**：
   - **标题测试**：只读每页标题，能否一气呵成复述完整论证？有主题词标题或逻辑跳跃先回 `brief.md` 改故事线。
   - **载体与动效分布**：看每页括号里的视觉载体（`Chart` / `Table` / `Diagram` / `Icon` / `Path` / `Image`）与 `Animate` 计数。有无连续 3 页 `Text-only`？有无未要求的 `Animate`？
2. **看 `contact-sheet.png`**：
   - 眯眼看缩略图：每页是否一眼能分出唯一视觉主角？
   - 底色和疏密是否有呼吸节奏？
   - 有无连续两页长得像孪生兄弟？
   - 内容页标题锚点是否纹丝不动？

---

## 2. 六维视觉打分（逐页看 `preview/slide-*.png`）

每页按 1–5 分审视，任何维度 ≤ 3 分必须进入精修轮：

| 维度 | 失分表现（必须改） | 精修手段 |
|---|---|---|
| **1. 焦点与留白** | 满屏同等大小块/字；内容堆在上半页、底部死白；大框套小框 | 放大唯一主角（占 50–65% 权重），弱化或去框其余项；用 `body` 吃满并显式 `justify-content` 锚定 |
| **2. 视觉丰富度** | 只是“标题 + 几行字 + 细横线”，显得干瘪像备忘录 | 升级为原生图表、三线商业表、比例条、SVG 结构图/流程图或图文分屏 |
| **3. 排版与字形** | 行太长、行距过紧、标题孤字换行、中英文粘连、字体单一无层次 | 用 `'IBM Plex Sans/Serif/Mono', 'Noto Sans CJK SC'` 拉开层次，按意群 `<br/>` 断行 |
| **4. 图表与表格工艺** | 表格满屏竖线格子；图表多色混乱；大数字复述最大值而非结论 | 表格改 `border:0 solid #000` + 细横线 + 重点行柔和底色；图表对照组全改中性灰，仅主系列用强调色 |
| **5. 表面与色彩克制** | 每个模块一种颜色；对比度发虚；装饰卡片泛滥 | 收回至单一主强调色 + 柔和 `surface` / `surface-accent` 表面层次 |
| **6. 动效克制** | 存在未要求的 `<Animate>` / `transition`，或出现 `fly-in` / `wipe-in` / `zoom-in` | 全部删除；需要分步讲述改用连续静态分页 |

---

## 3. 审计警告修复速查

| 警告/提示代码 | 根因 | 修复 |
|---|---|---|
| `unrequested_animation` / `flashy_animation` / `flashy_transition` | 加了默认不需要的动效或花哨入场/转场 | 删除 `<Animate>` 与 `transition`；需要渐进揭示改拆页 |
| `excessive_animation_steps` | 显式开启动效时单页点击步数 > 2 | 合并同组或拆成两张静态页 |
| `consecutive_text_only_slides` | 连续 ≥ 3 页没有视觉载体 | 将其中至少一页升级为 Chart / Table / SVG Diagram / 比例视觉 |
| `repetitive_layout_streak` | 连续 ≥ 3 页用了相同分栏网格 | 切换版式原型（见 [patterns.md](patterns.md)） |
| `boxed_table_grid` | 表格使用了默认全框格线 | 改为 `border:0 solid #000` + 行底细线 |
| `slide_too_dense` / `paragraph_too_long` | 把讲稿写上了画面 | 删从句与连接词，移进 `<Notes>` 或拆页 |
| `font_too_small` / `body_font_small` | 缩字号硬塞内容 | 恢复字号并精简文字 |
| `visual_clutter` | 渲染节点 > 26，装饰框过多 | 合并容器、去掉多余框线与装饰块 |
| `line_too_long` / `tight_leading` / `low_contrast` | 行宽 > 32em、行高偏紧或浅灰字看不清 | 收窄栏宽、调大行高、加深颜色靠字号降级 |
| `type_scale_sprawl` / `too_many_accents` / `title_position_shift` | 随手写字号、多饱和色、标题上下跳动 | 统一走 `design.xml` 的 `Style` 与页面骨架 |

---

## 4. 精修轮与交付说明

- 修改后输出到**新的版本目录**（如 `out/v2`），再次确认 `build.json` 零报错零警告，并重新查看改动页 PNG 与新版 `contact-sheet.png`。
- 交付时简洁说明：交付文件路径（优先 `.qppt`，附 `.pptx` / PDF / 预览图）、核心论断与页序、所选美学主题与字体配对、从 `v1` 到 `v2` 精修了什么，以及 `designAudit` 与实际看图范围。
