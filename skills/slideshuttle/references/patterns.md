# 高级视觉布局与信息图配方（Layout Patterns）

好 PPT 与“文档转 PPT”的分水岭在于：**用视觉结构承载逻辑，而不是把文字放进三张一样的白框里**。下面是 8 种经过渲染验证的高级配方，按每页信息关系选用并组合变化。

---

## Pattern 1 · 非对称雕塑感封面（Editorial Split Cover）
拒绝“居中大字 + 副标题 + 空荡荡的下半页”。左侧锚定核心结论，右侧用低干扰几何/数据意象或裁切图片平衡视觉重心。

```xml
<Slide id="cover" type="cover" background="#161A20">
  <Box id="frame" class="page" style="justify-content:space-between">
    <Text id="meta" class="mono-tag" style="color:var(--night-muted)">Q3 会员试点复盘 · 运营组 · 2026.10</Text>
    <Box id="hero" style="display:grid;grid-template-columns:8fr 4fr;gap:56px;align-items:end">
      <Box id="claim" style="display:flex;flex-direction:column;gap:28px">
        <Shape id="mark" style="width:72px;height:6px;background:var(--accent)"/>
        <Text id="title" class="display" style="color:var(--paper)">会员让复购成习惯，<br/>胜负在第一个月。</Text>
        <Text id="scope" class="text" style="color:var(--night-muted)">6 家试点门店 · 1 个季度 · 3,412 名新会员</Text>
      </Box>
      <!-- 右侧克制几何柱阵：呼应“第 4 周拉开差距”的核心故事 -->
      <Box id="motif" style="display:flex;align-items:end;justify-content:flex-end;gap:14px;height:280px">
        <Shape id="m1" style="width:42px;height:72px;background:var(--night-surface);border-radius:4px"/>
        <Shape id="m2" style="width:42px;height:112px;background:var(--night-surface);border-radius:4px"/>
        <Shape id="m3" style="width:42px;height:168px;background:#353E4B;border-radius:4px"/>
        <Shape id="m4" style="width:42px;height:248px;background:var(--accent);border-radius:4px"/>
      </Box>
    </Box>
  </Box>
</Slide>
```

---

## Pattern 2 · 主次分明的 KPI 摘要带（Anchored KPI Strip）
不要把 3 个指标做成 3 张完全相同的卡片！让常规指标保持无框通透，**只给真正需要行动的那一个指标加柔和底色表面与强调色**。

```xml
<Box id="figures" class="body" style="display:grid;grid-template-columns:1fr 1.15fr 1fr;gap:36px;align-items:center">
  <!-- 常规指标：无框、顶细线 -->
  <Box id="kpi-1" style="display:flex;flex-direction:column;gap:14px;padding:28px 0">
    <Shape id="r1" style="width:100%;height:2px;background:var(--ink)"/>
    <Text id="v1" class="figure">2.1×</Text>
    <Text id="l1" class="text" style="color:var(--ink)">8 周复购率是非会员的 2.1 倍</Text>
  </Box>
  <!-- 行动焦点指标：柔和强调底色 + 强调色数字 -->
  <Box id="kpi-2" style="display:flex;flex-direction:column;gap:14px;padding:32px;background:var(--surface-accent);border-radius:12px">
    <Shape id="r2" style="width:56px;height:4px;background:var(--accent)"/>
    <Text id="v2" class="figure" style="color:var(--accent)">62%</Text>
    <Text id="l2" class="text" style="color:var(--ink)">新会员首月只到店一次，是最大漏损</Text>
  </Box>
  <!-- 常规指标 -->
  <Box id="kpi-3" style="display:flex;flex-direction:column;gap:14px;padding:28px 0">
    <Shape id="r3" style="width:100%;height:2px;background:var(--ink)"/>
    <Text id="v3" class="figure">12 家</Text>
    <Text id="l3" class="text" style="color:var(--ink)">Q4 扩店覆盖全部门店，预算 ¥10.8 万</Text>
  </Box>
</Box>
```

---

## Pattern 3 · 极简三线商业表（Editorial Horizontal-Rule Table）
**绝不用默认全边框 Excel 格子表！** 在 `<Table>` 上设 `border:0 solid #000` 清除竖线和外框，只用表头底线 + 极细行底线，再对重点行用 `surface-accent` 柔和提亮。

```xml
<Table id="plan-table" columns="1.2 2.8 3.2 1.8" style="width:100%;font-size:18px;line-height:28px;color:var(--ink);border:0 solid #000">
  <Row style="border-bottom:2px solid #181C22;font-weight:700;color:var(--muted)">
    <Cell>时间</Cell>
    <Cell>核心动作</Cell>
    <Cell>落地标准</Cell>
    <Cell>负责人</Cell>
  </Row>
  <Row style="background:#F9EAE4;border-bottom:1px solid #DDD7CB">
    <Cell style="font-weight:700;color:#B53E1E">10 月</Cell>
    <Cell style="font-weight:700">上线“首月第二杯”半价</Cell>
    <Cell>新会员 30 天内自动触达核销</Cell>
    <Cell style="color:#57606A">门店运营</Cell>
  </Row>
  <Row style="border-bottom:1px solid #DDD7CB">
    <Cell style="font-weight:700">11 月</Cell>
    <Cell>复制到其余 6 家门店</Cell>
    <Cell>复用试点物料，店长培训 2 天</Cell>
    <Cell style="color:#57606A">区域经理</Cell>
  </Row>
  <Row style="border-bottom:1px solid #DDD7CB">
    <Cell style="font-weight:700">12 月</Cell>
    <Cell>首月二次到店率验收</Cell>
    <Cell>由 38% 提升至 55% 以上</Cell>
    <Cell style="color:#57606A">数据组</Cell>
  </Row>
</Table>
```

---

## Pattern 4 · 数据证据页（8:4 Chart + Delta Sidebar）
图表是绝对主角（占 65% 宽度）；对照系列用 `var(--contrast)` 中性灰，只有证明论断的曲线/柱子用 `var(--accent)`。侧栏放**差值/倍数**（绝不复述图表最大值），下方放解读和一行来源。

```xml
<Box id="grid" class="body" style="display:grid;grid-template-columns:8fr 4fr;gap:52px">
  <Box id="chart-panel" style="background:var(--surface);border-radius:12px;padding:24px 28px;display:flex;flex-direction:column">
    <Chart id="chart" type="line" class="chart" legend="top" markers="true" min="0" max="50" step="10" format="0&quot;%&quot;" style="flex-grow:1;flex-basis:0;min-height:0">
      <Labels>第 1 周|第 2 周|第 3 周|第 4 周|第 5 周|第 6 周|第 7 周|第 8 周</Labels>
      <Series name="会员">16 18 20 26 32 37 42 46</Series>
      <Series name="非会员">15 17 18 19 20 21 21 22</Series>
    </Chart>
  </Box>
  <Box id="reading" style="display:flex;flex-direction:column;justify-content:flex-end;gap:18px">
    <Text id="delta-label" class="mono-tag">第 8 周复购率差值</Text>
    <Text id="gap" class="figure" style="color:var(--accent)">+24<Span style="font-size:28px"> pp</Span></Text>
    <Text id="gap-detail" class="text" style="color:var(--ink)">会员 46% vs 非会员 22%</Text>
    <Shape id="divider" style="width:100%;height:1px;background:var(--rule)"/>
    <Text id="reading-note" class="text">前三周几乎重合，第 4 周起持续拉开。</Text>
    <Text id="source" class="caption">来源：6 家试点门店 POS，2026.07–09</Text>
  </Box>
</Box>
```

---

## Pattern 5 · 比例条呼吸转折页（Proportional Turn Slide）
转折页不只放一个大数字——底部配一条**精确比例视觉条（62% vs 38%）**，让观众在 1 秒内用眼睛而不是心算感受到体量。

```xml
<Slide id="gap" type="section" background="#B53E1E">
  <Box id="frame" class="page" style="justify-content:flex-end;gap:28px">
    <Text id="title" style="font-size:48px;line-height:62px;font-weight:700;color:#FFFFFF">
      <Span style="font-size:200px;line-height:196px">62%</Span><br/>的新会员，第一个月只来过一次。
    </Text>
    <Box id="ratio-bar" style="display:grid;grid-template-columns:62fr 38fr;gap:6px;height:14px">
      <Shape id="seg-lost" style="height:14px;background:#FFFFFF;border-radius:4px"/>
      <Shape id="seg-kept" style="height:14px;background:#E8A08B;border-radius:4px"/>
    </Box>
    <Box id="ratio-labels" style="display:flex;justify-content:space-between">
      <Text id="lbl-lost" class="text" style="color:#FFFFFF">首月仅到店 1 次 · 2,115 人（流失发生在习惯形成前）</Text>
      <Text id="lbl-kept" class="mono-tag" style="color:#FFFFFF">复购 ≥ 2 次 · 38%</Text>
    </Box>
  </Box>
</Slide>
```

---

## Pattern 6 · SVG 结构流 / 架构图（Architecture & Flow Diagram）
遇到系统架构、业务链路、转化漏斗，用 `Box` + `Shape`（带 `marker-end:arrow` 的连接线）+ Lucide `Icon` 画出真实的关系图，而不是写 4 条文字列表：

```xml
<Box id="flow" class="body" style="display:flex;align-items:center;gap:16px">
  <Box id="step-1" style="flex-grow:1;flex-basis:0;padding:28px;background:var(--surface);border:1px solid var(--rule);border-radius:12px;display:flex;flex-direction:column;gap:12px">
    <Text id="s1-tag" class="mono-tag">01 · INGEST</Text>
    <Text id="s1-head" class="section-head">边缘接入</Text>
    <Text id="s1-desc" class="text">就近节点缓存热点索引</Text>
  </Box>
  <Shape id="arr-1" shape="line" style="width:40px;height:0px;border:2px solid var(--accent);marker-end:arrow"/>
  <Box id="step-2" style="flex-grow:1;flex-basis:0;padding:28px;background:var(--surface-accent);border-radius:12px;display:flex;flex-direction:column;gap:12px">
    <Text id="s2-tag" class="mono-tag" style="color:var(--accent)">02 · RETRIEVE</Text>
    <Text id="s2-head" class="section-head">向量粗排</Text>
    <Text id="s2-desc" class="text" style="color:var(--ink)">P99 延迟 420ms → 90ms</Text>
  </Box>
  <Shape id="arr-2" shape="line" style="width:40px;height:0px;border:2px solid var(--rule);marker-end:arrow"/>
  <Box id="step-3" style="flex-grow:1;flex-basis:0;padding:28px;background:var(--surface);border:1px solid var(--rule);border-radius:12px;display:flex;flex-direction:column;gap:12px">
    <Text id="s3-tag" class="mono-tag">03 · SYNTH</Text>
    <Text id="s3-head" class="section-head">生成与校验</Text>
    <Text id="s3-desc" class="text">流式首字输出 ≤ 180ms</Text>
  </Box>
</Box>
```

---

## Pattern 7 · 非对称方案对照（Before vs After, `5fr 7fr`）
旧方案放在左侧窄栏、用低饱和灰底弱化；新方案放在右侧宽栏、白底 + 左侧 6px 强调色竖条突出主次，维度逐行对齐。

---

## Pattern 8 · 渐进分页替代动画（Progressive Static Build）
当需要“先抛问题、再揭晓高光答案”时，**不要加 `<Animate>`**：
- Slide N：呈现基线图表或完整架构（全部中性灰/原色）。
- Slide N+1：保持完全相同的标题锚点与骨架，仅将关键曲线/关键模块切换为 `var(--accent)` 并高亮右侧结论框。
翻页瞬间产生如 Keynote Magic Move 般的清晰聚焦，同时在 PDF、PNG、PPTX 和 WASM 预览里 **100% 一致、零多余点击**。
