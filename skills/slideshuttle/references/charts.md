# 引导型数据图表设计指南（Guided Data Storytelling）

普通图表只是把 Excel 搬上 PPT，观众要花 10 秒自己找重点；**好图表会在 1 秒内把观众的目光直接引到结论上**。做任何数据页前读一遍本指南。

---

## 1. 五大“视线引导”法则

1. **灰底聚焦（Spotlight Coloring）**：除证明论断的那 1 根柱子或 1 条曲线用 `var(--accent)` 外，其余历史期、竞品、对照组**一律压成中性灰 `var(--contrast)`**。柱状图支持逐柱 `colors="var(--contrast) var(--contrast) var(--accent)"`。
2. **目标 / 基准参考线（Target Line）**：给图表加上 `target="60" target-label="目标 60%" target-color="var(--accent)"`，一条虚线直接划清“达标 / 未达标”或“行业均值”，观众无需心算。
3. **去噪直标（Direct Labeling）**：分类 ≤ 7 个时，开启 `data-labels="value"` 并关闭网格线 `grid="false"`，让眼睛直接读数，消除网格噪音。
4. **排序与横向条形图（Sorted Horizontal Bar）**：类别名较长（> 4 个汉字）或超过 5 项排名对比时，一律用 `orient="horizontal"` 并**按数值降序排列**，把第 1 名或我方产品点亮为强调色。
5. **图表占主角 + 侧栏给差值**：数据页用 `8fr 4fr` 骨架，图表坐镇左侧白浮层（占 65% 权重），右侧放**差值 / 倍数 / 拐点含义**（绝不复述最大值）+ 1 行 16px 来源。

---

## 2. 选型决策树

| 你想证明什么 | 最佳图表 | 视线引导技巧 |
|---|---|---|
| 某一项大幅领先 / 出现突破 | **单柱聚焦柱状图** | 其余柱 `var(--contrast)`，突破柱 `var(--accent)` + `target` 基准线 + `grid="false"` |
| Top N 排名 / 长名称渠道对比 | **排序横向条形图** | `orient="horizontal"` 降序排列 + `data-labels="value"` + 焦点项高亮 |
| 时间趋势 / 拐点分化 | **双线对照折线图** | 我方用 `var(--accent)` + `markers="true"`，对照用 `var(--contrast)`，可加 `target` |
| 单指标持续增长趋势 | **半透明面积图** | `color="#1D4ED828"`（引擎自动绘制 2.5px 不透明顶边线）+ 目标虚线 |
| 体量（柱）与效率/增速（线）并看 | **柱线组合图** | 柱系列用柔和浅色/灰，折线系列用 `var(--accent)` + `markers="true"` |
| 单一占比突出（≤ 4 项） | **环形图 + 居中大数字** | `type="doughnut"`，主扇区用 `var(--accent)`，其余灰阶；正中叠加巨型百分比 |
| 100% 内部结构演变 | **百分比堆叠柱/面积图** | `stack="percent"`，只把关键层级用强调色，其余按同色系浅灰阶区分 |
| 两变量相关性 / 象限分布 | **散点图** | `type="scatter"` + `target` 划出达标横线 + 右侧点名异常高潜点 |

---

## 3. 七套精雕图表 XML 配方

### 配方 1 · 单柱聚焦 + 目标参考线（Spotlight Bar）
```xml
<Box id="chart-card" style="background:var(--surface);border-radius:12px;padding:24px 28px;display:flex;flex-direction:column">
  <Chart id="rev-spotlight" type="bar" class="chart" legend="none" grid="false"
         data-labels="value" min="0" max="90" format="0&quot;%&quot;"
         target="60" target-label="年度目标 60%" target-color="var(--accent)"
         style="flex-grow:1;flex-basis:0;min-height:0">
    <Labels>Q1|Q2|Q3|Q4</Labels>
    <Series name="续约率" colors="var(--contrast) var(--contrast) var(--contrast) var(--accent)">38 46 54 74</Series>
  </Chart>
</Box>
```

### 配方 2 · 排序横向条形图（Ranked Horizontal Bar）
```xml
<Chart id="channels" type="bar" orient="horizontal" class="chart" legend="none" grid="false"
       data-labels="value" format="0.0&quot;%&quot;"
       target="4.0" target-label="行业均值 4.0%" target-color="var(--muted)"
       style="flex-grow:1;flex-basis:0;min-height:0">
  <Labels>企业微信私域|门店扫码|老客裂变|自然搜索|信息流投放</Labels>
  <Series name="首月转化率" colors="var(--accent) var(--contrast) var(--contrast) var(--contrast) var(--contrast)">7.8 5.2 4.6 3.1 1.9</Series>
</Chart>
```

### 配方 3 · 拐点折线 + 基准线（Inflection Line + Benchmark）
```xml
<Chart id="retention" type="line" class="chart" legend="top" markers="true"
       min="0" max="60" step="15" format="0&quot;%&quot;"
       target="40" target-label="留存健康线 40%" target-color="var(--muted)"
       style="flex-grow:1;flex-basis:0;min-height:0">
  <Labels>第 1 周|第 2 周|第 3 周|第 4 周|第 5 周|第 6 周|第 7 周|第 8 周</Labels>
  <Series name="实验组" color="var(--accent)">16 19 23 31 38 43 47 51</Series>
  <Series name="对照组" color="var(--contrast)">15 17 18 19 20 21 21 22</Series>
</Chart>
```

### 配方 4 · 杂志风半透明面积图（Editorial Translucent Area）
给 `<Series color>` 传带透明度的 8 位色值（如 `#1D4ED828`），SlideShuttle 自动叠加一条清晰的不透明 2.5px 顶边线：
```xml
<Chart id="arr-area" type="area" class="chart" legend="none"
       min="0" max="120" step="30" format="&quot;¥&quot;0&quot;M&quot;"
       target="100" target-label="破亿里程碑" target-color="var(--accent)"
       style="flex-grow:1;flex-basis:0;min-height:0">
  <Labels>2023 Q1|2023 Q3|2024 Q1|2024 Q3|2025 Q1|2025 Q3|2026 Q1</Labels>
  <Series name="ARR" color="#1D4ED828">18 27 39 54 72 91 112</Series>
</Chart>
```

### 配方 5 · 规模与效率组合图（Combo Bar + Line）
```xml
<Chart id="combo" type="bar" class="chart" legend="top" markers="true"
       min="0" max="100" step="25" format="0"
       style="flex-grow:1;flex-basis:0;min-height:0">
  <Labels>Q1|Q2|Q3|Q4</Labels>
  <Series name="投放门店数" color="var(--contrast)">24 38 56 80</Series>
  <Series name="单店达标率(%)" type="line" color="var(--accent)">42 51 68 84</Series>
</Chart>
```

### 配方 6 · 环形图 + 居中核心大数字（Doughnut Hero）
把 `Chart` 与居中的核心数字放进同一个 `position:relative` 容器，视觉冲击力远超普通饼图（切片严格 ≤ 4 项）：
```xml
<Box id="ring-wrap" style="position:relative;width:440px;height:440px">
  <Chart id="share" type="doughnut" class="chart" legend="bottom" data-labels="none"
         style="position:absolute;left:0;top:0;width:440px;height:440px">
    <Labels>复购会员|首单新客|企业团购</Labels>
    <Series name="营收占比" colors="var(--accent) var(--contrast) #DDD7CB">68 22 10</Series>
  </Chart>
  <Box id="ring-center" style="position:absolute;left:120px;top:148px;width:200px;display:flex;flex-direction:column;align-items:center;gap:4px">
    <Text id="ring-num" style="font-size:64px;line-height:68px;font-weight:700;color:var(--accent);text-align:center">68%</Text>
    <Text id="ring-sub" class="caption" style="text-align:center">来自复购会员</Text>
  </Box>
</Box>
```

### 配方 7 · 双小图并列对比（Small Multiples）
把两个子市场/两个版本用 **完全相同的 `min` / `max`** 并排摆放，比把 6 条线挤在一张图里清晰 10 倍：
```xml
<Box id="multiples" class="body" style="display:grid;grid-template-columns:1fr 1fr;gap:32px">
  <Box id="m-left" style="background:var(--surface);border-radius:12px;padding:24px;display:flex;flex-direction:column;gap:12px">
    <Text id="l-head" class="section-head">一线城市 · 增速企稳</Text>
    <Chart id="c-left" type="bar" class="chart" legend="none" grid="false" data-labels="value" min="0" max="60" format="0&quot;%&quot;" style="flex-grow:1;flex-basis:0;min-height:0">
      <Labels>Q1|Q2|Q3|Q4</Labels>
      <Series name="增速" colors="var(--contrast) var(--contrast) var(--contrast) var(--ink)">28 26 25 24</Series>
    </Chart>
  </Box>
  <Box id="m-right" style="background:var(--surface);border-radius:12px;padding:24px;display:flex;flex-direction:column;gap:12px">
    <Text id="r-head" class="section-head" style="color:var(--accent)">新一线城市 · 连续加速</Text>
    <Chart id="c-right" type="bar" class="chart" legend="none" grid="false" data-labels="value" min="0" max="60" format="0&quot;%&quot;" target="40" target-label="爆发线 40%" target-color="var(--accent)" style="flex-grow:1;flex-basis:0;min-height:0">
      <Labels>Q1|Q2|Q3|Q4</Labels>
      <Series name="增速" colors="var(--contrast) var(--contrast) var(--accent) var(--accent)">22 31 44 53</Series>
    </Chart>
  </Box>
</Box>
```

---

## 4. 图表反模式自查
- **绝不**把 6 个以上类别塞进饼图/环形图 → 改横向排序条形图，尾部合并为“其他”。
- **绝不**让所有柱子五颜六色（每根换一个高饱和颜色）→ 用灰底单柱高亮或低冲突数据色板（见 [themes.md](themes.md) 第 5 节）。
- **绝不**在 `data-labels="value"` 已经清晰可读时还保留满屏网格线 → 设 `grid="false"`。
- **绝不**截断柱状图 0 基线来夸大差异（折线图可按需设 `min` 聚焦变化区间，但须在讲稿中交代口径）。
