# 配图策略：自主搜图、本地素材接入与杂志级图文构图

真实摄影、产品界面截图和场景照片能立刻消除“纯文字 PPT 的干瘪感”。**优先检查用户本地工作区素材；若缺少视觉配图且当前 Agent 环境具备联网搜索、浏览器或生图工具，应主动自己找图/生图，不要只用干巴巴的文字和色块凑数。**

SlideShuttle 要求所有图片为 **PNG 或 JPEG**，且必须**存放在工程目录内**（如 `deck/media/`）。

---

## 1. 引导 Agent 自主找图（使用你自身已有的工具）

### 优先级顺序
1. **先盘点本地素材**：先检查用户提到的目录或当前工作区里的 `assets/`、`images/`、`screenshots/`、`docs/` 等文件夹，看是否已有真实产品截图、Logo、现场照、实验图。真实一手素材永远优先于网图。
2. **用自身联网搜索 / 浏览器工具自主搜图**：若无本地素材且你需要封面氛围图、行业场景照、建筑/人物/硬件实景：
   - **按“视觉氛围 + 主题 + 构图方向”写检索词**（英文词命中高质量开源图库概率最高），例如：
     - 封面横图：`site:unsplash.com OR site:commons.wikimedia.org minimalist coffee bar interior warm light wide`
     - 科技/架构氛围：`minimalist server room architecture dark lighting editorial photography`
     - 公开版权素材源优先：**Unsplash、Pexels、Wikimedia Commons、Openverse、Pixabay**，或官网官方新闻图（Press Kit）。
   - **严格筛图 4 条红线**：
     1. 坚决拒绝带水印的图库预览图（Getty / Shutterstock / 视觉中国 / iStock 带字样缩略图）。
     2. 确认能拿到高分辨率直链（长边 ≥ 1000px，封面/半屏图优先 ≥ 1280px）。
     3. **构图方向与画框一致**：横向封面/宽框找横图（`landscape`），右半屏竖框找竖图（`portrait`），圆形头像找主体居中的图。
     4. **色调与整套主题协调**：暖纸主题配暖光自然色，暗黑主题配低明度暗调摄影，避免高饱和廉价配色把页面质感拉垮。
3. **如环境具备图像生成工具**：当需要高度贴合主题的抽象插画、概念封面或找不到无版权风险的实景图时，可直接按当前主题色板（在提示词中写明背景色、主强调色与构图留白区）生成定制配图并保存到 `deck/media/`。

### 把找到的网图落盘到工程目录
拿到图片的直接 URL 后，用 `scripts/media.py fetch` 下载、校验 PNG/JPEG 像素尺寸并自动把来源署名记入 `deck/media/CREDITS.md`（若原图是 WebP/AVIF，脚本会自动尝试用本机工具转为 PNG）：

```bash
python3 scripts/media.py fetch "<你搜到的直链 URL>" \
  --out deck/media --name hero-coffee \
  --attribution "Photo by <作者> via <来源>"
```

---

## 2. 导入用户本地素材（单文件或整个文件夹）

SlideShuttle 沙箱禁止引用工程目录外的绝对路径。用户提供本机图片、产品截图、Logo 或文件夹时，用 `scripts/media.py add` 安全复制到 `deck/media/`，脚本会自动校验格式、必要时转换 WebP/HEIC/BMP、输出精确分辨率、宽高比与可直接粘贴的 XML：

```bash
# 导入单张本地素材
python3 scripts/media.py add /path/to/product-screenshot.webp \
  --out deck/media --name product-ui

# 批量导入整个素材文件夹
python3 scripts/media.py add /path/to/photos/ --out deck/media

# 检查工程内所有素材尺寸与有效性
python3 scripts/media.py inspect deck/media
```

---

## 3. 图文构图 4 条铁律

1. **先定画框方向再挑图**：绝不把竖图塞进横幅硬裁，也绝不用 `object-fit:fill` 把照片压扁。
2. **截图与 Logo 用 `contain`，摄影图用 `cover`**：UI 截图、架构图、品牌 Logo 必须 `object-fit:contain` 完整展示不切边；氛围摄影用 `object-fit:cover` 填满画框。
3. **字压图必须加渐变暗幕（Scrim）**：绝对不要把文字直接叠在明暗复杂的照片上。必须在图片之上叠一层 `linear-gradient` 暗幕 `Box`（如底部 `#12151AE8` 渐隐到顶部 `#12151A22`），确保文字对比度 ≥ 4.5:1。
4. **看图验质**：渲染出 PNG 后必须肉眼检查照片是否裁掉了关键主体（如人脸额头被切掉 → 调 `object-position: center top`）、截图文字是否过小糊掉、暗幕是否够深。署名写入 `<Notes>` 与 `media/CREDITS.md`，不在画面打水印。

---

## 4. 四套杂志级图文构图配方

### 配方 A · 全出血摄影 + 渐变暗幕封面（Full-Bleed Scrim Cover）
```xml
<Slide id="cover" type="cover" background="url(media/hero-coffee.jpg)">
  <Box id="scrim" style="width:1280px;height:720px;padding:56px 64px 64px 64px;display:flex;flex-direction:column;justify-content:space-between;background:linear-gradient(to top, #12151AE8 0%, #12151A88 48%, #12151A22 100%)">
    <Text id="meta" class="mono-tag" style="color:#E2E8F0">Q3 门店体验升级 · 2026.10</Text>
    <Box id="claim" style="display:flex;flex-direction:column;gap:22px;max-width:860px">
      <Shape id="mark" style="width:72px;height:6px;background:var(--accent-on-dark)"/>
      <Text id="title" class="display" style="color:#FFFFFF">把等待的 3 分钟，<br/>变成第二次回访的理由。</Text>
      <Text id="scope" class="text" style="color:#CBD5E1">12 家核心门店动线与会员体验重塑方案</Text>
    </Box>
  </Box>
</Slide>
```

### 配方 B · 50/50 全高杂志图文分屏（Editorial Split Photo）
左半边留白讲核心判断与数字，右半边满高摄影直达画布边缘：
```xml
<Slide id="scene" type="content" background="#F6F3EC">
  <Box id="split" style="width:1280px;height:720px;display:grid;grid-template-columns:7fr 5fr">
    <Box id="left" style="padding:56px 56px 64px 64px;display:flex;flex-direction:column;justify-content:space-between">
      <Text id="title" class="title">首月第二杯半价在取餐口完成转化，而非 App 弹窗</Text>
      <Box id="proof" style="display:flex;flex-direction:column;gap:18px">
        <Text id="stat" class="figure" style="color:var(--accent)">3.4×</Text>
        <Text id="copy" class="text" style="color:var(--ink)">门店现场核销转化率是线上推送的 3.4 倍，且客单价更高。</Text>
        <Text id="src" class="caption">来源：6 家试点门店 90 天核销追踪</Text>
      </Box>
    </Box>
    <Image id="photo" src="media/counter-scene.jpg" style="width:100%;height:720px;object-fit:cover"/>
  </Box>
</Slide>
```

### 配方 C · 产品 UI 截图展示框（Product Mockup + Callouts）
展示软件界面、本地截图或工作成果时，放入带柔和阴影和圆角的白底展示框，绝不把截图裸贴在背景上：
```xml
<Box id="grid" class="body" style="display:grid;grid-template-columns:7.5fr 4.5fr;gap:48px;align-items:center">
  <Box id="shot-frame" style="background:var(--surface);padding:16px;border-radius:14px;border:1px solid var(--rule);box-shadow:0 12px 30px #181C221A">
    <Image id="ui" src="media/product-ui.png" style="width:100%;height:420px;object-fit:contain;border-radius:8px"/>
  </Box>
  <Box id="points" style="display:flex;flex-direction:column;gap:28px">
    <Box id="p1" style="display:flex;flex-direction:column;gap:8px">
      <Text id="p1-h" class="section-head">一屏完成核销</Text>
      <Text id="p1-t" class="text">收银台扫码 2 秒触发首月复购券，无需跳转小程序。</Text>
    </Box>
    <Shape id="div" style="width:100%;height:1px;background:var(--rule)"/>
    <Box id="p2" style="display:flex;flex-direction:column;gap:8px">
      <Text id="p2-h" class="section-head">实时回流门店看板</Text>
      <Text id="p2-t" class="text">店长每日晨会直接追踪 30 天内二次到店进度。</Text>
    </Box>
  </Box>
</Box>
```

### 配方 D · 圆形 / 六边形裁切人物与案例卡（Portrait Strip）
```xml
<Image id="avatar-1" src="media/founder.jpg" style="width:120px;height:120px;object-fit:cover;object-position:center top;border-radius:50%;border:2px solid var(--rule)"/>
```
