# 多类配色与美学主题系统（12 套场景方案 + 专业图表色阶）

不要让所有演示稿都长成同一套米色+红橙配色。写 `design.xml` 前，先按**内容气质与受众**从以下 4 大视觉家族（12 套经过 WCAG 对比度检验的方案）中选定 1 套，再搭配对应的数据图表色阶。

> **字体配对原则**：通过 `python3 scripts/build.py --doctor --bootstrap` 检查可用字体。
> - 中英混排优先写字体列表，例如 `'IBM Plex Sans', 'Noto Sans CJK SC'`（西文与数字自动使用 IBM Plex，中文无缝回退 Noto CJK）。
> - 杂志/研究风标题可用 `'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'`（如无 Noto Serif CJK 则用 `'IBM Plex Serif', 'Noto Sans CJK SC'`）。
> - 离线仅 `Noto Sans CJK SC` 时，直接写 `font-family="Noto Sans CJK SC"`。

---

## 家族 A · 商业与战略（Executive & Consulting）

### 1. `warm-executive` — 暖纸赤陶（季度复盘 / 董事会 / 咨询汇报）
- **画布表面**：`paper #F6F3EC` · `surface #FFFFFF` · `surface-accent #F9EAE4` · `rule #DDD7CB`
- **墨色与强调**：`ink #181C22` · `muted #57606A` · `accent #B53E1E` · `accent-on-dark #E87A5A` · `contrast #B4AEA3`
- **深色封面/收束**：`night #161A20` · `night-surface #222831` · `night-muted #9CA5B0`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + 标签 `'IBM Plex Mono', 'Noto Sans CJK SC'`

### 2. `classic-navy` — 经典深海蓝（麦肯锡/投行战略 / 企业年度规划）
- **画布表面**：`paper #F7F9FC` · `surface #FFFFFF` · `surface-accent #E6EEF9` · `rule #D5DFEC`
- **墨色与强调**：`ink #0F2342` · `muted #4A5B75` · `accent #1248A0` · `accent-on-dark #60A5FA` · `contrast #9FB0C7`
- **第二语义点睛**（仅好坏/风险对比）：`signal #B45309`（暖琥珀）
- **深色封面/收束**：`night #0B1B34` · `night-surface #15294A` · `night-muted #9BB0CE`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'`

### 3. `forest-editorial` — 杂志松针绿（深度行业洞察 / ESG / 品牌与研究报告）
- **画布表面**：`paper #FAF8F4` · `surface #F1EDE4` · `surface-accent #E3EFEA` · `rule #D8D2C5`
- **墨色与强调**：`ink #1A1918` · `muted #58554F` · `accent #195945` · `accent-on-dark #5EEAD4` · `contrast #ACA69B`
- **深色封面/收束**：`night #15211D` · `night-surface #20312B` · `night-muted #A3B5AE`
- **字体**：大标题 `'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'`；正文 `'IBM Plex Sans', 'Noto Sans CJK SC'`

---

## 家族 B · 科技与产品（Tech, AI & SaaS）

### 4. `swiss-tech` — 瑞士极简钴蓝（系统架构 / 工程评审 / B2B SaaS）
- **画布表面**：`paper #F8FAFC` · `surface #FFFFFF` · `surface-accent #EAF2FF` · `rule #DCE3EC`
- **墨色与强调**：`ink #0F172A` · `muted #475569` · `accent #1D4ED8` · `accent-on-dark #60A5FA` · `contrast #94A3B8`
- **深色封面/收束**：`night #0B1120` · `night-surface #162033` · `night-muted #94A3B8`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + 指标/延迟/代码 `'IBM Plex Mono', 'Noto Sans CJK SC'`

### 5. `linear-dark` — 暗黑电光青（开发者大会 / AI 产品发布 / 技术 Keynote）
- **画布表面**：`paper #0B0F17` · `surface #141B26` · `surface-accent #102B2A` · `rule #253042`
- **墨色与强调**：`ink #F3F6FA` · `muted #94A3B8` · `accent #14B8A6` · `accent-on-dark #2DD4BF` · `contrast #475569`
- **呼吸反切页**：浅底 `#F3F6FA` + 深墨 `#0B0F17` + 强调 `#0D9488`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + `'IBM Plex Mono', 'Noto Sans CJK SC'`

### 6. `obsidian-amber` — 曜石暖琥珀（硬件发布 / 顶级路演 / 高张力 Pitch）
- **画布表面**：`paper #111113` · `surface #1B1C20` · `surface-accent #2B2214` · `rule #2D2F36`
- **墨色与强调**：`ink #F5F5F4` · `muted #A1A1AA` · `accent #F59E0B` · `accent-on-dark #FBBF24` · `contrast #52525B`
- **呼吸反切页**：暖白 `#FAF7F2` + 炭黑 `#111113` + 强调 `#B45309`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + `'IBM Plex Mono', 'Noto Sans CJK SC'`

### 7. `violet-ai` — 现代靛紫（大模型 / Agent 平台 / 创新产品介绍）
- **画布表面**：`paper #FAFAFE` · `surface #FFFFFF` · `surface-accent #EEF2FF` · `rule #E2E6F3`
- **墨色与强调**：`ink #111322` · `muted #4E5470` · `accent #4338CA` · `accent-on-dark #818CF8` · `contrast #9CA3AF`
- **深色封面/收束**：`night #0F1020` · `night-surface #1A1C33` · `night-muted #A3A8C3`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + `'IBM Plex Mono', 'Noto Sans CJK SC'`

---

## 家族 C · 数据、金融与研究（Data, Finance & Research）

### 8. `ft-salmon` — 财经粉纸（金融时报风格 / 宏观研报 / 投研数据叙事）
- **画布表面**：`paper #FFF1E5` · `surface #FFF9F4` · `surface-accent #F2DFCE` · `rule #DEC9B7`
- **墨色与强调**：`ink #1F1D1A` · `muted #5C544B` · `accent #0D7680`（深金融青）· `accent-on-dark #5EEAD4` · `contrast #B5A79B`
- **第二对比色**（多空/负向）：`crimson #990F3D`（FT 酒红）
- **深色封面/收束**：`night #1C2B2D` · `night-surface #283D40` · `night-muted #A4BABD`
- **字体**：标题 `'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'`；正文 `'IBM Plex Sans', 'Noto Sans CJK SC'`

### 9. `data-clean` — 纯白数据蓝（经营分析 / BI 报表 / A/B 实验评估）
- **画布表面**：`paper #FFFFFF` · `surface #F4F6F9` · `surface-accent #EBF2FF` · `rule #E2E8F0`
- **墨色与强调**：`ink #111827` · `muted #4B5563` · `accent #0F62FE` · `accent-on-dark #60A5FA` · `contrast #9CA3AF`
- **深色封面/收束**：`night #111827` · `night-surface #1F2937` · `night-muted #9CA3AF`
- **字体**：`'IBM Plex Sans', 'Noto Sans CJK SC'` + 表格数字 `'IBM Plex Mono', 'Noto Sans CJK SC'`

### 10. `academic-ink` — 学术藏青赭（论文答辩 / 技术白皮书 / 科学分享）
- **画布表面**：`paper #FCFCFA` · `surface #F3F2EC` · `surface-accent #F4ECE1` · `rule #DCDAD0`
- **墨色与强调**：`ink #1B2432` · `muted #525D6E` · `accent #9A3412`（稳重赭石）· `accent-on-dark #FB923C` · `contrast #9AA3B0`
- **深色封面/收束**：`night #161E2B` · `night-surface #232E40` · `night-muted #9AA5B8`
- **字体**：标题 `'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'`；正文 `'IBM Plex Sans', 'Noto Sans CJK SC'`

---

## 家族 D · 品牌、创意与设计（Brand & Creative）

### 11. `nordic-clay` — 北欧暖砂陶（消费品牌 / 建筑与工业设计 / 文化提案）
- **画布表面**：`paper #F2EFE9` · `surface #FAF8F5` · `surface-accent #E7DDD3` · `rule #D6CFC4`
- **墨色与强调**：`ink #231F1D` · `muted #5E5650` · `accent #8C4A27`（焦糖陶土）· `accent-on-dark #DDA17E` · `contrast #A8A096`
- **深色封面/收束**：`night #231F1D` · `night-surface #332D2A` · `night-muted #B5ACA4`
- **字体**：`'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'` + `'IBM Plex Sans', 'Noto Sans CJK SC'`

### 12. `midnight-editorial` — 午夜珊瑚（品牌年度发布 / 创意策略 / 文化叙事）
- **画布表面**：`paper #F8F5EE` · `surface #FFFFFF` · `surface-accent #FCECE6` · `rule #DFD9CC`
- **墨色与强调**：`ink #0F172A` · `muted #475569` · `accent #C2410C` · `accent-on-dark #FB923C` · `contrast #94A3B8`
- **深色封面/收束**：`night #0F172A` · `night-surface #1E293B` · `night-muted #94A3B8`
- **字体**：`'IBM Plex Serif', 'Noto Serif CJK SC', 'Noto Sans CJK SC'` + `'IBM Plex Sans', 'Noto Sans CJK SC'`

---

## 5. 专业数据图表四类配色体系（配合 `charts.md` 使用）

页面 UI 坚持单一强调色，但**数据图表按数据语义选择以下 4 类色阶**（审计脚本已将图表系列色与页面 UI 装饰色分开检查）：

| 色阶类型 | 使用场景 | 推荐色板（浅底版） |
|---|---|---|
| **1. 单点聚焦（Spotlight）** | 突出 1 个冠军/本方/拐点（80% 商业图表首选） | 主角 `var(--accent)` + 其余 `var(--contrast)` / `#D1D5DB` |
| **2. 语义正负（Diverging）** | 增长 vs 下降、达标 vs 风险、我方 vs 竞品 | 正向 `#0D7680`（深青）或 `#15803D`（松绿）· 负向 `#B53E1E`（赤陶）或 `#990F3D`（酒红）· 中性 `#94A3B8` |
| **3. 顺序深浅（Sequential）** | 堆叠占比、分层漏斗、年代演进（同色系 4 阶） | 蓝系：`#1D4ED8 #3B82F6 #93C5FD #DBEAFE`<br/>青系：`#0D7680 #2A9DA6 #88CED4 #D7EFF1`<br/>暖系：`#B53E1E #D97757 #EBB49F #F7DFD6` |
| **4. 多类区分（Categorical ≤ 4 色）** | 必须同时区分 3–4 个独立业务线/地区（禁高饱和彩虹） | 编辑部 4 色：`#1D4ED8 #0D9488 #D97706 #64748B`<br/>财经 4 色：`#0D7680 #990F3D #D97706 #5C544B` |

> **暗底图表注意**：在 `linear-dark` / `obsidian-amber` 深色画布上画图表时，把 `chart-colors` 切换到高明度版本（如 `#2DD4BF #60A5FA #FBBF24 #64748B`），保证暗底上清晰锐利。

---

## 6. 通用 `design.xml` 骨架（替换上方任意一套 Token 即可）

```xml
<Library>
  <Token name="paper" value="#F6F3EC"/>
  <Token name="surface" value="#FFFFFF"/>
  <Token name="surface-accent" value="#F9EAE4"/>
  <Token name="rule" value="#DDD7CB"/>
  <Token name="ink" value="#181C22"/>
  <Token name="muted" value="#57606A"/>
  <Token name="accent" value="#B53E1E"/>
  <Token name="accent-on-dark" value="#E87A5A"/>
  <Token name="contrast" value="#B4AEA3"/>
  <Token name="night" value="#161A20"/>
  <Token name="night-surface" value="#222831"/>
  <Token name="night-muted" value="#9CA5B0"/>

  <!-- 画布骨架：内容页标题统一锚定在 (64, 56)，body 吃满剩余高度 -->
  <Style name="page">width:1280px;height:720px;padding:56px 64px 64px 64px;display:flex;flex-direction:column;gap:36px</Style>
  <Style name="body">flex-grow:1;flex-basis:0;min-height:0</Style>

  <!-- 字号阶梯（48px 以下 <= 5 级） -->
  <Style name="display">font-size:74px;line-height:92px;font-weight:700</Style>
  <Style name="title">font-size:40px;line-height:52px;font-weight:700;color:var(--ink)</Style>
  <Style name="section-head">font-size:26px;line-height:36px;font-weight:700;color:var(--ink)</Style>
  <Style name="text">font-size:21px;line-height:32px;color:var(--muted)</Style>
  <Style name="caption">font-size:16px;line-height:24px;color:var(--muted)</Style>
  <Style name="mono-tag">font-family:'IBM Plex Mono', 'Noto Sans CJK SC';font-size:16px;line-height:24px;color:var(--muted)</Style>
  <Style name="figure">font-size:108px;line-height:112px;font-weight:700;color:var(--ink)</Style>
  <Style name="chart">font-size:16px;color:var(--muted);chart-colors:var(--accent) var(--contrast)</Style>
</Library>
```
