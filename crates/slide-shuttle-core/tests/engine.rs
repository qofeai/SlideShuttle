use slide_shuttle_core::{
    baseline::{self, Acceptance, Baseline},
    import::inspect_pptx,
    pptx::export_pptx,
    *,
};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read, Write},
};

fn resources() -> Resources {
    Resources {
        fonts: vec![
            FontResource {
                family: Some("DejaVu Sans".into()),
                bytes: include_bytes!("fonts/DejaVuSans.ttf").to_vec(),
            },
            FontResource {
                family: Some("DejaVu Sans".into()),
                bytes: include_bytes!("fonts/DejaVuSans-Bold.ttf").to_vec(),
            },
        ],
        images: BTreeMap::new(),
    }
}
fn doc(body: &str) -> String {
    format!(
        r#"<Deck width="640px" height="360px" font-family="DejaVu Sans"><Slide id="p">{body}</Slide></Deck>"#
    )
}
fn simple() -> String {
    doc(
        r##"<Box id="flow" style="width:600px;padding:20px;display:flex;flex-direction:column;gap:10px"><Text id="title" style="height:50px;font-size:24px;line-height:32px;font-weight:700">Hello native world</Text><Text id="body" style="height:70px;font-size:18px;line-height:28px">One source, multiple outputs.</Text><Shape id="logo" style="width:80px;height:40px;background:#09A88F"/></Box>"##,
    )
}
fn compile(source: &str) -> (Deck, Resources, Scene, Vec<u8>) {
    let d = parse(source).unwrap();
    let r = resources();
    let s = layout(&d, &r).unwrap();
    assert!(!s.has_errors(), "{:?}", s.diagnostics);
    let bytes = export_pptx(&s, &r, "fixture-export").unwrap();
    (d, r, s, bytes)
}
fn zip_read(bytes: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..z.len())
        .map(|i| {
            let mut f = z.by_index(i).unwrap();
            let mut b = Vec::new();
            f.read_to_end(&mut b).unwrap();
            (f.name().into(), b)
        })
        .collect()
}
fn zip_write(entries: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (n, b) in entries {
        z.start_file(n, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}
fn base() -> (Baseline, Deck, Resources, import::Snapshot) {
    let (d, r, _, b) = compile(&simple());
    let snap = inspect_pptx(&b).unwrap();
    let base = Baseline::new(d.clone(), snap.clone(), baseline::profile(&r).unwrap()).unwrap();
    (base, d, r, snap)
}

#[test]
fn native_render_and_editable_package_are_repeatable() {
    let (d, r, s, b) = compile(&simple());
    assert_eq!(export_pptx(&s, &r, "fixture-export").unwrap(), b);
    let png = render::render_png(&s, 0, &r, 1.0).unwrap();
    let image = image::load_from_memory(&png).unwrap();
    assert_eq!((image.width(), image.height()), (640, 360));
    assert_eq!(render::render_png(&s, 0, &r, 1.0).unwrap(), png);
    let pdf = render::render_pdf(&s, &r).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(render::render_pdf(&s, &r).unwrap(), pdf);
    let parts = zip_read(&b);
    let slide = std::str::from_utf8(&parts["ppt/slides/slide1.xml"]).unwrap();
    assert!(slide.contains("<a:t xml:space=\"preserve\">Hello native world"));
    assert!(!parts.keys().any(|p| p.contains("/media/")));
    let imported = import::import_pptx(&b).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let imported = parse_files("deck.xml", &imported.files).unwrap();
    assert_eq!(imported.slides.len(), d.slides.len());
    let scene = layout(&imported, &r).unwrap();
    assert!(!scene.has_errors(), "{:?}", scene.diagnostics);
}
#[test]
fn grid_span_flex_and_component_ids() {
    let source = r#"<Deck font-family="DejaVu Sans"><Token name="gap" value="20px"/><Component name="Label"><Text id="text" style="height:50px">${value}</Text></Component><Slide id="p"><Box id="g" style="width:600px;display:grid;grid-template-columns:1fr 2fr;gap:var(--gap)"><Use id="a" component="Label" value="First"/><Use id="b" component="Label" value="Second"/><Text id="wide" style="grid-column:1 / span 2;height:50px">Wide</Text></Box></Slide></Deck>"#;
    let (_, _, s, _) = compile(source);
    let items = &s.pages[0].items;
    let a = items.iter().find(|i| i.id == "a/text").unwrap();
    let b = items.iter().find(|i| i.id == "b/text").unwrap();
    let wide = items.iter().find(|i| i.id == "wide").unwrap();
    assert!((a.rect.width - 193.3333).abs() < 0.01);
    assert!((b.rect.x - 213.3333).abs() < 0.01);
    assert_eq!(wide.rect.width, 600.0);
}
#[test]
fn rejects_unknown_attributes_css_and_inline_layout() {
    for inner in [
        r#"<Text id="t" src="ignored">X</Text>"#,
        r#"<Text id="t" style="filter:blur(2px)">X</Text>"#,
        r#"<Text id="t"><Span style="width:20px">X</Span></Text>"#,
        r#"<Text id="t">A</Text><Text id="t">B</Text>"#,
    ] {
        assert!(parse(&doc(inner)).is_err(), "{inner}");
    }
    assert!(
        parse(r#"<Deck><Style name="unused">unknown:yes</Style><Slide id="p"/></Deck>"#).is_err()
    );
}
#[test]
fn tokens_entities_and_components_are_bounded() {
    assert!(parse(r#"<!DOCTYPE Deck [<!ENTITY x "bad">]><Deck><Slide id="p"/></Deck>"#).is_err());
    assert!(parse(r#"<Deck><Token name="x" value="var(--x)"/><Slide id="p"><Box id="b" style="width:var(--x)"/></Slide></Deck>"#).is_err());
    assert!(parse(r#"<Deck><Component name="C"><Use id="r" component="C"/></Component><Slide id="p"><Use id="x" component="C"/></Slide></Deck>"#).is_err());
    assert!(parse(&doc(r#"<Path id="x" d="m 1 2 l 3 4"/>"#)).is_ok());
    assert!(parse(&doc(r#"<Path id="x" d="M 1 2 Q 3"/>"#)).is_err());
}
#[test]
fn later_declarations_override_shorthands_like_css() {
    let source = r##"<Deck width="640px" height="360px" font-family="DejaVu Sans"><Style name="pad">padding-top:40px</Style><Slide id="p"><Box id="a" style="padding-top:50px;padding:0;width:100px;height:100px"><Shape id="x" style="width:10px;height:10px;background:#000"/></Box><Box id="b" class="pad" style="padding:0;width:100px;height:100px"><Shape id="y" style="width:10px;height:10px;background-color:#000;background:#FFF"/></Box></Slide></Deck>"##;
    let (_, _, s, _) = compile(source);
    let item = |id: &str| s.pages[0].items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(item("x").rect.y, 0.0);
    assert_eq!(item("y").rect.y, 100.0);
    assert_eq!(item("y").fill, Color::WHITE);
}
#[test]
fn many_token_references_are_not_cycles() {
    let refs = ["var(--p)"; 4].join(" ");
    let source = format!(
        r#"<Deck font-family="DejaVu Sans"><Token name="p" value="1px"/><Slide id="p"><Box id="b" style="padding:{refs};margin:{refs};gap:var(--p);left:var(--p);top:var(--p);width:var(--p);height:var(--p)"/></Slide></Deck>"#
    );
    assert!(parse(&source).is_ok());
    let fan = (0..15)
        .map(|i| {
            format!(
                r#"<Token name="t{}" value="var(--t{i}) var(--t{i})"/>"#,
                i + 1
            )
        })
        .collect::<String>();
    let source = format!(
        r#"<Deck><Token name="t0" value="1px"/>{fan}<Slide id="p"><Box id="b" style="width:var(--t15)"/></Slide></Deck>"#
    );
    assert!(parse(&source).unwrap_err().to_string().contains("64 KiB"));
}
#[test]
fn errors_name_every_failing_element_with_its_position() {
    let error = parse(&doc(
        r#"<Text id="a" style="filter:x">A</Text><Box id="ok"><Shape id="b" shape="star"/></Box>"#,
    ))
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("line 1, column 76: unsupported CSS property filter"),
        "{error}"
    );
    assert!(
        error.contains("line 1, column 127: unknown Shape shape star; use an OOXML preset name"),
        "{error}"
    );
    let d = parse(&doc(
        r#"<Text id="t" style="width:9px;height:9px;font-weight:700;font-style:italic">X</Text>"#,
    ))
    .unwrap();
    let error = layout(&d, &resources()).unwrap_err().to_string();
    assert!(
        error.starts_with("line 1, column 76: font face not supplied"),
        "{error}"
    );
}
fn project(files: &[(&str, &str)]) -> Result<Deck> {
    let files = files.iter().copied().collect::<BTreeMap<_, _>>();
    parse_project("deck.xml", files["deck.xml"], |path| {
        files
            .get(path)
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Invalid(format!("missing {path}")))
    })
}
#[test]
fn projects_split_pages_and_share_libraries() {
    let deck = project(&[
        ("deck.xml", r#"<Deck font-family="DejaVu Sans"><Library src="design/system.xml"/><Slide src="pages/./a.xml"/><Slide id="inline"><Box id="title"/></Slide><Slide src="pages/b.xml"/></Deck>"#),
        ("design/system.xml", r#"<Library><Token name="gap" value="8px"/><Style name="h">height:40px;padding:var(--gap)</Style><Component name="Label"><Text id="text" class="h">${value}</Text></Component></Library>"#),
        ("pages/a.xml", r#"<Slide id="a"><Text id="title" class="h">A</Text><Use id="l" component="Label" value="x"/></Slide>"#),
        ("pages/b.xml", r#"<Slide id="b"><Text id="title" class="h">B</Text></Slide>"#),
    ])
    .unwrap();
    assert_eq!(
        deck.slides
            .iter()
            .map(|s| s.id.as_str())
            .collect::<Vec<_>>(),
        ["a", "inline", "b"]
    );
    let a = &deck.slides[0].nodes;
    assert_eq!((a[0].id.as_str(), a[1].id.as_str()), ("title", "l/text"));
    assert_eq!(a[0].style["padding-top"], "8px");
    assert_eq!(a[1].source.file, "design/system.xml");
    assert_eq!(deck.slides[2].nodes[0].source.file, "pages/b.xml");
    let (_, _, s, _) = compile(
        r#"<Deck width="640px" height="360px" font-family="DejaVu Sans"><Slide id="a"><Text id="t" style="height:40px">A</Text></Slide><Slide id="b"><Text id="t" style="height:40px">B</Text></Slide></Deck>"#,
    );
    assert_eq!(s.pages[1].items[0].id, "t");
}
#[test]
fn project_errors_name_their_file_and_stay_inside_the_project() {
    let error = project(&[
        ("deck.xml", r#"<Deck><Slide src="pages/a.xml"/><Slide src="../secret.xml"/><Slide src="pages/missing.xml"/></Deck>"#),
        ("pages/a.xml", "<Slide id=\"a\">\n  <Text id=\"t\" style=\"filter:x\">A</Text><Text id=\"t\">B</Text></Slide>"),
    ])
    .unwrap_err()
    .to_string();
    for expected in [
        "deck.xml line 1, column 33: ../secret.xml: references must be relative paths inside the project",
        "deck.xml line 1, column 61: missing pages/missing.xml",
        "pages/a.xml line 2, column 3: unsupported CSS property filter",
        "pages/a.xml line 2, column 41: invalid or duplicate id: t",
    ] {
        assert!(error.contains(expected), "{expected}\n{error}");
    }
    let error = project(&[
        (
            "deck.xml",
            r#"<Deck><Library src="lib.xml"/><Slide id="s"/></Deck>"#,
        ),
        ("lib.xml", r#"<Library><Slide id="x"/></Library>"#),
    ])
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("lib.xml line 1, column 10: a <Library> holds only"),
        "{error}"
    );
}
#[test]
fn rich_text_lists_decorations_and_links_round_trip() {
    let source = doc(
        r##"<Text id="t" style="width:600px;height:330px;font-size:20px;line-height:30px;vertical-align:middle">
      <P>Plain <Span style="text-decoration:underline line-through;background-color:#FDE68A">marked</Span> H<Span style="vertical-align:sub">2</Span>O <Span style="letter-spacing:4px">wide</Span> <A href="https://example.com">link</A></P>
      <List type="number" start="3" style="margin-top:10px"><Item>three
        <List><Item>nested</Item></List>
      </Item><Item>four</Item></List>
    </Text>"##,
    );
    let d = parse(&source).unwrap();
    let Kind::Text { paragraphs } = &d.slides[0].nodes[0].kind else {
        panic!("expected text")
    };
    let markers = paragraphs
        .iter()
        .map(|p| p.list.map(|l| (l.ordered, l.level, l.number)))
        .collect::<Vec<_>>();
    assert_eq!(
        markers,
        [
            None,
            Some((true, 0, 3)),
            Some((false, 1, 1)),
            Some((true, 0, 4))
        ]
    );
    assert_eq!(paragraphs[1].spans[0].text, "three");
    assert_eq!(paragraphs[1].style["margin-top"], "10px");
    assert!(!paragraphs[3].style.contains_key("margin-top"));
    let (_, r, s, pptx) = compile(&source);
    let Draw::Text { marks, glyphs, .. } = &s.pages[0].items[0].kind else {
        panic!("expected text")
    };
    let count = |kind: &MarkKind| marks.iter().filter(|m| &m.kind == kind).count();
    assert_eq!(count(&MarkKind::Highlight), 1);
    assert_eq!(
        count(&MarkKind::Line),
        3,
        "underline + strike, and the link underline"
    );
    assert_eq!(count(&MarkKind::Link("https://example.com".into())), 1);
    let glyph = |text: &str| glyphs.iter().find(|g| g.text == text).unwrap();
    assert!(glyph("2").y > glyph("H").y && glyph("2").size < glyph("H").size);
    assert!(
        glyph("3").x < glyph("t").x,
        "the number marker hangs left of its item"
    );
    let parts = zip_read(&pptx);
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<a:buAutoNum type="arabicPeriod" startAt="3"/>"#,
        "<a:buChar char=\"–\"/>",
        r#"u="sng" strike="sngStrike""#,
        r#"baseline="-25000""#,
        r#"spc="300""#,
        "<a:highlight>",
        "<a:hlinkClick r:id=",
        r#"anchor="ctr""#,
    ] {
        assert!(slide.contains(native), "{native}");
    }
    assert!(
        String::from_utf8_lossy(&parts["ppt/slides/_rels/slide1.xml.rels"])
            .contains(r#"Target="https://example.com" TargetMode="External""#)
    );
    let pdf = render::render_pdf(&s, &r).unwrap();
    assert!(pdf.windows(19).any(|w| w == b"https://example.com"));
    let imported = import::import_pptx(&pptx).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    assert_eq!(
        render::render_png(&again, 0, &r, 1.0).unwrap(),
        render::render_png(&s, 0, &r, 1.0).unwrap(),
        "export → import must reproduce the same page"
    );
}
#[test]
fn rich_text_rejects_mixed_content_and_unsafe_links() {
    for inner in [
        r#"<Text id="t">loose <P>p</P></Text>"#,
        r#"<Text id="t"><P style="color:#F00">p</P></Text>"#,
        r#"<Text id="t"><A href="javascript:alert(1)">x</A></Text>"#,
        r##"<Text id="t"><A href="https://x.y" style="color:#000">x</A></Text>"##,
        r#"<Text id="t"><List type="roman"><Item>x</Item></List></Text>"#,
        r#"<Text id="t"><List><P>x</P></List></Text>"#,
    ] {
        assert!(parse(&doc(inner)).is_err(), "{inner}");
    }
    let d = parse(&doc(r#"<Box id="b" style="vertical-align:middle"/>"#)).unwrap();
    assert!(layout(&d, &resources()).is_err());
}
fn png(color: [u8; 4], w: u32, h: u32) -> Vec<u8> {
    let mut b = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(w, h, image::Rgba(color)))
        .write_to(&mut b, image::ImageFormat::Png)
        .unwrap();
    b.into_inner()
}
#[test]
fn visual_styles_render_export_and_import_round_trip() {
    let mut r = resources();
    r.images
        .insert("photo.png".into(), png([9, 168, 143, 255], 40, 20));
    let source = r##"<Deck width="640px" height="360px" font-family="DejaVu Sans">
      <Slide id="a" background="linear-gradient(135deg, #F8FAFC, #E0F2FE 60%, #BAE6FD)">
        <Shape id="card" style="position:absolute;left:20px;top:20px;width:200px;height:100px;background:#FFFFFF;border-radius:12px;box-shadow:0 10px 20px #00000080"/>
        <Shape id="radial" shape="ellipse" style="position:absolute;left:260px;top:20px;width:100px;height:100px;background:radial-gradient(#FFFFFF, #0369A1)"/>
        <Shape id="tilt" style="position:absolute;left:400px;top:60px;width:160px;height:60px;background:#22C55E;transform:scaleX(-1) rotate(30deg)"/>
        <Shape id="dash" style="position:absolute;left:20px;top:160px;width:200px;height:80px;border:3px dashed #0F766E"/>
        <Shape id="arrow" shape="line" style="position:absolute;left:260px;top:200px;width:200px;height:0px;border:3px solid #0F172A;marker-start:oval;marker-end:arrow"/>
        <Image id="photo" src="photo.png" style="position:absolute;left:500px;top:160px;width:100px;height:50px;transform:rotate(10deg);box-shadow:4px 4px 0 #000000"/>
        <Text id="label" style="position:absolute;left:20px;top:280px;width:300px;height:40px;transform:rotate(-5deg)">Tilted label</Text>
      </Slide>
      <Slide id="b" background="url(photo.png)"><Shape id="x" style="width:10px;height:10px;background:#000"/></Slide>
    </Deck>"##;
    let d = parse(source).unwrap();
    let s = layout(&d, &r).unwrap();
    assert!(!s.has_errors(), "{:?}", s.diagnostics);
    let item = |id: &str| s.pages[0].items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(
        item("tilt").turn,
        Turn {
            rotate: 330.0,
            flip_x: true,
            flip_y: false
        }
    );
    assert_eq!(
        item("arrow").rect.height,
        0.0,
        "a line's stroke takes no box space"
    );
    let page = image::load_from_memory(&render::render_png(&s, 0, &r, 1.0).unwrap())
        .unwrap()
        .to_rgba8();
    assert!(
        page.get_pixel(120, 125)[0] < page.get_pixel(120, 150)[0],
        "the card casts a soft shadow"
    );
    assert!(
        page.get_pixel(310, 70)[0] > page.get_pixel(268, 70)[0],
        "the radial gradient is lightest at the center"
    );
    let pdf = render::render_pdf(&s, &r).unwrap();
    let parts = zip_read(&export_pptx(&s, &r, "visual").unwrap());
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<a:lin ang="2700000" scaled="0"/>"#,
        r#"<a:gs pos="60000">"#,
        r#"<a:path path="circle">"#,
        "<a:outerShdw ",
        r#"rot="19800000" flipH="1""#,
        r#"<a:prstDash val="dash"/>"#,
        r#"<a:headEnd type="oval""#,
        r#"<a:tailEnd type="triangle""#,
    ] {
        assert!(slide.contains(native), "{native}");
    }
    assert!(String::from_utf8_lossy(&parts["ppt/slides/slide2.xml"]).contains("<a:blipFill"));
    let imported = import::import_pptx(&zip_write(&parts)).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let mut r2 = r.clone();
    r2.images.extend(imported.assets.clone());
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r2).unwrap();
    for i in 0..2 {
        let a = image::load_from_memory(&render::render_png(&s, i, &r, 1.0).unwrap())
            .unwrap()
            .to_rgba8();
        let b = image::load_from_memory(&render::render_png(&again, i, &r2, 1.0).unwrap())
            .unwrap()
            .to_rgba8();
        let off = a
            .pixels()
            .zip(b.pixels())
            .filter(|(x, y)| x.0.iter().zip(y.0).any(|(p, q)| p.abs_diff(q) > 16))
            .count();
        assert!(
            off < 50,
            "page {i}: {off} pixels differ after export → import"
        );
    }
    assert!(pdf.len() > 1000);
}
#[test]
fn visual_styles_reject_what_cannot_be_drawn_consistently() {
    for (inner, why) in [
        (
            r#"<Shape id="s" style="width:9px;height:9px;marker-end:arrow"/>"#,
            "markers on a rectangle",
        ),
        (
            r#"<Box id="b" style="transform:rotate(9deg)"><Shape id="s"/></Box>"#,
            "rotated container",
        ),
        (
            r#"<Text id="t" style="width:90px;height:30px;box-shadow:2px 2px #000">x</Text>"#,
            "shadow on an invisible text box",
        ),
        (
            r#"<Text id="t" style="width:90px;height:30px;background:#FFF;transform:rotate(5deg)">x</Text>"#,
            "rotated text box",
        ),
        (
            r#"<Shape id="s" style="width:9px;height:9px;background:linear-gradient(to bottom right, #000, #FFF)"/>"#,
            "corner direction",
        ),
        (
            r#"<Shape id="s" style="width:9px;height:9px;transform:skewX(9deg)"/>"#,
            "skew",
        ),
    ] {
        let failed = parse(&doc(inner)).and_then(|d| layout(&d, &resources()).map(|_| ()));
        assert!(failed.is_err(), "{why}");
    }
}
#[test]
fn preset_shapes_are_native_and_round_trip() {
    let source = doc(
        r##"<Shape id="arrow" shape="rightArrow" adjust="30000 60000" style="position:absolute;left:20px;top:20px;width:200px;height:100px;background:#2563EB"/>
        <Shape id="can" shape="can" style="position:absolute;left:260px;top:20px;width:100px;height:120px;background:#EA580C;border:2px solid #0F172A"/>
        <Shape id="elbow" shape="bentConnector3" style="position:absolute;left:20px;top:180px;width:200px;height:100px;border:2px solid #0F172A;marker-end:arrow"/>
        <Shape id="bubble" shape="wedgeRoundRectCallout" style="position:absolute;left:400px;top:20px;width:200px;height:100px;background:#FDE68A"/>"##,
    );
    let (_, r, s, pptx) = compile(&source);
    let page = image::load_from_memory(&render::render_png(&s, 0, &r, 1.0).unwrap())
        .unwrap()
        .to_rgba8();
    assert_eq!(
        page.get_pixel(30, 70).0,
        [37, 99, 235, 255],
        "inside the arrow shaft"
    );
    assert_eq!(
        page.get_pixel(30, 30).0,
        [255, 255, 255, 255],
        "above the 30% shaft"
    );
    let top = page.get_pixel(310, 28).0;
    let body = page.get_pixel(310, 100).0;
    assert!(top[0] > body[0], "the can's lid is a lightened sub-path");
    let slide = String::from_utf8(zip_read(&pptx)["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<a:prstGeom prst="rightArrow"><a:avLst><a:gd name="adj1" fmla="val 30000"/><a:gd name="adj2" fmla="val 60000"/></a:avLst>"#,
        r#"prst="can""#,
        r#"prst="bentConnector3""#,
        r#"<a:tailEnd type="triangle""#,
    ] {
        assert!(slide.contains(native), "{native}");
    }
    let imported = import::import_pptx(&pptx).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    assert_eq!(
        render::render_png(&again, 0, &r, 1.0).unwrap(),
        render::render_png(&s, 0, &r, 1.0).unwrap()
    );
    for (inner, why) in [
        (
            r#"<Shape id="s" shape="rightArrow" adjust="1 2 3"/>"#,
            "too many adjust values",
        ),
        (
            r#"<Shape id="s" shape="rightArrow" adjust="wide"/>"#,
            "non-numeric adjust",
        ),
        (
            r#"<Shape id="s" shape="star5" style="width:9px;height:9px;marker-end:arrow"/>"#,
            "markers on a closed preset",
        ),
    ] {
        let failed = parse(&doc(inner)).and_then(|d| layout(&d, &resources()).map(|_| ()));
        assert!(failed.is_err(), "{why}");
    }
}
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/></svg>"#;
#[test]
fn icons_and_clipped_images_render_export_and_import() {
    let mut r = resources();
    r.images
        .insert("icons/check.svg".into(), ICON.as_bytes().to_vec());
    r.images
        .insert("photo.png".into(), png([9, 168, 143, 255], 80, 40));
    let source = doc(
        r##"<Icon id="check" src="icons/check.svg" style="position:absolute;left:20px;top:20px;width:96px;height:96px;color:#DC2626"/>
        <Image id="avatar" src="photo.png" style="position:absolute;left:160px;top:20px;width:100px;height:100px;object-fit:cover;border-radius:50%;border:3px solid #0F172A"/>
        <Image id="hex" src="photo.png" shape="hexagon" style="position:absolute;left:300px;top:20px;width:120px;height:100px;object-fit:cover;object-position:left center"/>
        <Path id="wave" d="M 0 50 q 25 -50 50 0 t 50 0 A 20 20 0 0 1 140 50" viewBox="140 60" style="position:absolute;left:20px;top:160px;width:280px;height:120px;border:4px solid #2563EB;stroke-linecap:round"/>"##,
    );
    let d = parse(&source).unwrap();
    let s = layout(&d, &r).unwrap();
    assert!(!s.has_errors(), "{:?}", s.diagnostics);
    let page = image::load_from_memory(&render::render_png(&s, 0, &r, 1.0).unwrap())
        .unwrap()
        .to_rgba8();
    assert_eq!(
        page.get_pixel(68, 32).0[..3],
        [220, 38, 38],
        "the circle stroke takes the icon color"
    );
    assert_eq!(
        page.get_pixel(68, 48).0,
        [255, 255, 255, 255],
        "an outline icon is not filled"
    );
    assert_eq!(
        page.get_pixel(163, 23).0,
        [255, 255, 255, 255],
        "the avatar corner is clipped away"
    );
    assert_eq!(
        page.get_pixel(210, 70).0,
        [9, 168, 143, 255],
        "the avatar center shows the image"
    );
    let parts = zip_read(&export_pptx(&s, &r, "media").unwrap());
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<a:path w="96000" h="96000" fill="none" stroke="1">"#,
        r#"cap="rnd""#,
        "<a:round/>",
        r#"<a:prstGeom prst="roundRect"><a:avLst><a:gd name="adj" fmla="val 50000"/>"#,
        r#"<a:prstGeom prst="hexagon">"#,
        r#"<a:srcRect l="0" r="40000""#,
    ] {
        assert!(slide.contains(native), "{native}");
    }
    let imported = import::import_pptx(&zip_write(&parts)).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let page_xml = &imported.files["pages/page-1.xml"];
    assert!(page_xml.contains(r#"shape="hexagon""#) && page_xml.contains("stroke-linecap:round"));
    let mut r2 = r.clone();
    r2.images.extend(imported.assets.clone());
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r2).unwrap();
    let back = image::load_from_memory(&render::render_png(&again, 0, &r2, 1.0).unwrap())
        .unwrap()
        .to_rgba8();
    let off = page
        .pixels()
        .zip(back.pixels())
        .filter(|(a, b)| a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 16))
        .count();
    assert!(off < 200, "{off} pixels differ after export → import");
    for (inner, why) in [
        (
            r##"<Icon id="i" src="icons/check.svg" style="width:9px;height:9px;background:#000"/>"##,
            "icon background",
        ),
        (
            r#"<Image id="i" src="photo.png" shape="hexagon" style="width:9px;height:9px;border-radius:2px"/>"#,
            "radius on a clipped image",
        ),
        (
            r#"<Path id="p" d="M 0 0 L" viewBox="10 10"/>"#,
            "broken path data",
        ),
    ] {
        let mut r = r.clone();
        r.images
            .insert("icons/check.svg".into(), ICON.as_bytes().to_vec());
        let failed = parse(&doc(inner)).and_then(|d| layout(&d, &r).map(|_| ()));
        assert!(failed.is_err(), "{why}");
    }
    let mut bad = resources();
    bad.images.insert(
        "icons/x.svg".into(),
        br#"<svg viewBox="0 0 2 2"><text>x</text></svg>"#.to_vec(),
    );
    let failed = layout(
        &parse(&doc(r#"<Icon id="x" src="icons/x.svg"/>"#)).unwrap(),
        &bad,
    );
    assert!(
        failed
            .unwrap_err()
            .to_string()
            .contains("<text> is not supported")
    );
}
#[test]
fn tables_span_style_collapse_borders_and_round_trip() {
    let source = doc(
        r##"<Table id="t" columns="2 1 1" style="position:absolute;left:20px;top:20px;width:400px;font-size:16px;line-height:22px;border:1px solid #CBD5E1">
          <Row style="background:#0F172A;color:#FFFFFF;font-weight:700"><Cell rowspan="2">Item</Cell><Cell colspan="2" style="text-align:center">Quarter</Cell></Row>
          <Row style="background:#0F172A;color:#FFFFFF"><Cell>Q1</Cell><Cell>Q2</Cell></Row>
          <Row style="height:60px"><Cell><List><Item>one</Item><Item>two</Item><Item>three</Item></List></Cell><Cell style="vertical-align:top">12</Cell><Cell style="background:#DCFCE7">18</Cell></Row>
          <Row style="border-top:3px dashed #DC2626"><Cell>Total</Cell><Cell>30</Cell><Cell>36</Cell></Row>
        </Table>"##,
    );
    let (_, r, s, pptx) = compile(&source);
    let item = &s.pages[0].items[0];
    let Draw::Table { grid, rows, .. } = &item.kind else {
        panic!("expected a table")
    };
    assert_eq!(grid.len(), 10);
    assert!(
        rows[2] > 60.0,
        "a row height is a minimum; three list lines grow it"
    );
    let total = grid.iter().find(|c| c.row == 3 && c.col == 1).unwrap();
    let above = grid.iter().find(|c| c.row == 2 && c.col == 1).unwrap();
    assert_eq!(total.borders[0].width, 3.0);
    assert_eq!(
        above.borders[2], total.borders[0],
        "a shared edge resolves to one border"
    );
    let slide = String::from_utf8(zip_read(&pptx)["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<a:tc rowSpan="2">"#,
        r#"<a:tc gridSpan="2">"#,
        r#"<a:tc hMerge="1">"#,
        r#"<a:tc vMerge="1">"#,
        r#"anchor="t""#,
        r#"<a:lnT w="28575"><a:solidFill><a:srgbClr val="DC2626">"#,
        "<a:buChar",
    ] {
        assert!(slide.contains(native), "{native}");
    }
    let imported = import::import_pptx(&pptx).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    let (a, b) = (
        image::load_from_memory(&render::render_png(&s, 0, &r, 1.0).unwrap())
            .unwrap()
            .to_rgba8(),
        image::load_from_memory(&render::render_png(&again, 0, &r, 1.0).unwrap())
            .unwrap()
            .to_rgba8(),
    );
    let off = a
        .pixels()
        .zip(b.pixels())
        .filter(|(x, y)| x.0.iter().zip(y.0).any(|(p, q)| p.abs_diff(q) > 16))
        .count();
    assert!(off < 20, "{off} pixels differ after export → import");
    for (inner, why) in [
        (
            r#"<Table id="t"><Row><Cell colspan="2">a</Cell></Row><Row><Cell>b</Cell></Row></Table>"#,
            "row not filled",
        ),
        (
            r#"<Table id="t" columns="1 1"><Row><Cell rowspan="3">a</Cell><Cell>b</Cell></Row></Table>"#,
            "span past the table",
        ),
        (
            r#"<Table id="t"><Row><Cell style="width:9px">a</Cell></Row></Table>"#,
            "layout property on a cell",
        ),
        (
            r#"<Table id="t"><Row>loose<Cell>a</Cell></Row></Table>"#,
            "text outside a cell",
        ),
    ] {
        assert!(parse(&doc(inner)).is_err(), "{why}");
    }
}
#[test]
fn declared_font_family_must_be_in_its_file() {
    let mut r = resources();
    r.fonts[0].family = Some("Brand".into());
    let error = layout(&parse(&simple()).unwrap(), &r)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("Brand is not in its file; the file provides: DejaVu Sans"),
        "{error}"
    );
}
#[test]
fn chart_labels_that_do_not_fit_are_errors() {
    let d = parse(&doc(
        r##"<Chart id="c" style="width:300px;height:200px"><Labels>An extremely long category label|B</Labels><Series name="S" color="#2563EB">1 2</Series></Chart>"##,
    ))
    .unwrap();
    let s = layout(&d, &resources()).unwrap();
    let overflow = s
        .diagnostics
        .iter()
        .filter(|d| d.code == "chart_label_overflow")
        .collect::<Vec<_>>();
    assert_eq!(overflow.len(), 1, "{overflow:?}");
    assert_eq!(overflow[0].node_id, "c");
    assert!(
        overflow[0]
            .message
            .contains("An extremely long category label")
    );
}
#[test]
fn missing_fonts_and_glyphs_are_errors() {
    let d = parse(&simple()).unwrap();
    assert!(layout(&d, &Resources::default()).is_err());
    let mut r = resources();
    r.fonts.pop();
    assert!(layout(&d, &r).is_err());
    let d = parse(&doc(r#"<Text id="t" style="height:80px">中文</Text>"#)).unwrap();
    assert!(layout(&d, &resources()).is_err());
}
#[test]
fn overflow_prevents_export_and_render() {
    let d = parse(&doc(
        r#"<Text id="t" style="width:40px;height:10px">Too much text in this tiny box</Text>"#,
    ))
    .unwrap();
    let r = resources();
    let s = layout(&d, &r).unwrap();
    assert!(s.diagnostics.iter().any(|d| d.code == "text_overflow"));
    assert!(export_pptx(&s, &r, "x").is_err());
    assert!(render::render_png(&s, 0, &r, 1.0).is_err());
}

#[test]
fn empty_pptx_text_bodies_preserve_lines_shapes_and_paths() {
    let source = doc(
        r##"<Shape id="line" shape="line" style="position:absolute;left:20px;top:20px;width:384px;height:0px;border:2px solid #FF0000"/><Shape id="oval" shape="ellipse" style="position:absolute;left:30px;top:60px;width:150px;height:60px;background:#09A88F"/><Path id="triangle" d="M 0 0 L 100 0 L 50 100 Z" viewBox="100 100" style="position:absolute;left:220px;top:60px;width:100px;height:100px;background:#1D4ED8"/>"##,
    );
    let (_, r, original, bytes) = compile(&source);
    let expected_png = render::render_png(&original, 0, &r, 1.0).unwrap();
    let mut parts = zip_read(&bytes);
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    let blank_body = "<p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"en-US\"/></a:p><a:p><a:r><a:t> </a:t></a:r></a:p></p:txBody>";
    let placeholder = format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"9\" name=\"Empty placeholder\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"0\" y=\"1905000\"/><a:ext cx=\"3657600\" cy=\"0\"/></a:xfrm><a:noFill/></p:spPr>{blank_body}</p:sp>"
    );
    let slide = slide
        .replace("</p:sp>", &format!("{blank_body}</p:sp>"))
        .replace("</p:spTree>", &format!("{placeholder}</p:spTree>"));
    parts.insert("ppt/slides/slide1.xml".into(), slide.into_bytes());
    let imported = import::import_pptx(&zip_write(&parts)).unwrap();
    assert_eq!(imported.snapshot.objects.len(), 4);
    let deck = parse_files("deck.xml", &imported.files).unwrap();
    let nodes = &deck.slides[0].nodes;
    assert!(matches!(&nodes[0].kind, Kind::Shape { shape } if shape.is("line")));
    assert!(matches!(&nodes[1].kind, Kind::Shape { shape } if shape.is("ellipse")));
    assert!(matches!(&nodes[2].kind, Kind::Path { .. }));
    assert!(
        matches!(&nodes[3].kind, Kind::Text{paragraphs} if paragraphs.iter().flat_map(|p| &p.spans).all(|s|s.text.is_empty()))
    );
    let scene = layout(&deck, &r).unwrap();
    assert!(!scene.has_errors(), "{:?}", scene.diagnostics);
    assert_eq!(
        scene.pages[0].items.len(),
        4,
        "empty placeholder retains its identity"
    );
    assert_eq!(
        render::render_png(&scene, 0, &r, 1.0).unwrap(),
        expected_png,
        "empty txBody must not change the original line/shape/path pixels"
    );
    assert!(render::render_pdf(&scene, &r).is_ok());
    assert!(export_pptx(&scene, &r, "empty-body-rebuild").is_ok());
}

#[test]
fn visible_pptx_text_in_zero_height_objects_still_reports_overflow() {
    let (_, r, _, bytes) = compile(&doc(
        r#"<Shape id="object" style="width:384px;height:0px"/>"#,
    ));
    let mut parts = zip_read(&bytes);
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    let body = "<p:txBody><a:bodyPr lIns=\"0\" rIns=\"0\" tIns=\"0\" bIns=\"0\"/><a:lstStyle/><a:p><a:r><a:rPr><a:latin typeface=\"DejaVu Sans\"/></a:rPr><a:t>Visible text</a:t></a:r></a:p></p:txBody>";
    parts.insert(
        "ppt/slides/slide1.xml".into(),
        slide
            .replace("</p:sp>", &format!("{body}</p:sp>"))
            .into_bytes(),
    );
    let imported = import::import_pptx(&zip_write(&parts)).unwrap();
    let deck = parse_files("deck.xml", &imported.files).unwrap();
    assert!(matches!(&deck.slides[0].nodes[0].kind, Kind::Text { .. }));
    let scene = layout(&deck, &r).unwrap();
    assert!(scene.diagnostics.iter().any(|d| d.code == "text_overflow"));
    assert!(render::render_png(&scene, 0, &r, 1.0).is_err());
}
#[test]
fn bounds_and_nested_group_are_checked() {
    let d = parse(&doc(
        r#"<Shape id="t" style="position:absolute;left:630px;width:30px;height:30px"/>"#,
    ))
    .unwrap();
    assert!(layout(&d, &resources()).unwrap().has_errors());
    let d = parse(&doc(r#"<Group id="a"><Group id="b"/></Group>"#)).unwrap();
    assert!(layout(&d, &resources()).is_err());
}
#[test]
fn simple_gradient_is_native_and_imported() {
    let (_, r, s, b) = compile(&doc(
        r##"<Shape id="g" style="width:200px;height:100px;background:linear-gradient(to right, #FF0000, #0000FF)"/>"##,
    ));
    let im = image::load_from_memory(&render::render_png(&s, 0, &r, 1.0).unwrap())
        .unwrap()
        .to_rgba8();
    assert!(im.get_pixel(10, 50)[0] > 200);
    assert!(im.get_pixel(190, 50)[2] > 200);
    assert!(render::render_pdf(&s, &r).is_ok());
    assert!(
        std::str::from_utf8(&zip_read(&b)["ppt/slides/slide1.xml"])
            .unwrap()
            .contains("<a:gradFill")
    );
    let imported = import::import_pptx(&b).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    assert!(
        imported.files["pages/page-1.xml"].contains("background:linear-gradient(90deg, #FF0000")
    );
}
#[test]
fn tables_charts_workbook_and_groups_are_real_objects() {
    let body = r##"<Group id="group" style="height:50px"><Text id="gt" style="height:40px">Movable group</Text></Group><Box id="grid" style="display:grid;grid-template-columns:1fr 1fr;width:620px;height:250px;gap:20px"><Table id="tbl" style="height:200px;font-size:16px;line-height:24px"><Row><Cell>Item</Cell><Cell>Count</Cell></Row><Row><Cell>A</Cell><Cell>3</Cell></Row></Table><Chart id="chart" type="line" style="height:230px"><Labels>Q1|Q2</Labels><Series name="Revenue" color="#09A88F">3 8</Series></Chart></Box>"##;
    let (source, resources, _, b) = compile(&doc(body));
    let snapshot = inspect_pptx(&b).unwrap();
    let baseline = Baseline::new(
        source.clone(),
        snapshot.clone(),
        baseline::profile(&resources).unwrap(),
    )
    .unwrap();
    assert!(
        baseline::review(&baseline, &source, &resources, Some(&snapshot), &snapshot)
            .unwrap()
            .changes
            .is_empty()
    );
    let parts = zip_read(&b);
    let slide = std::str::from_utf8(&parts["ppt/slides/slide1.xml"]).unwrap();
    for t in ["<p:grpSp>", "<a:tbl>", "<c:chart"] {
        assert!(slide.contains(t));
    }
    let chart = std::str::from_utf8(&parts["ppt/charts/chart1.xml"]).unwrap();
    assert!(chart.contains("<c:lineChart>"));
    assert!(chart.contains("Sheet1!$B$2:$B$3"));
    let wb = zip_read(&parts["ppt/embeddings/chart1.xlsx"]);
    let sheet = std::str::from_utf8(&wb["xl/worksheets/sheet1.xml"]).unwrap();
    assert!(sheet.contains("<c r=\"B3\"><v>8</v></c>"));
    let imp = import::import_pptx(&b).unwrap();
    let d = parse_files("deck.xml", &imp.files).unwrap();
    assert!(!layout(&d, &resources).unwrap().has_errors());
}
#[test]
fn every_chart_type_is_a_native_chart_and_round_trips() {
    let body = r##"<Box id="g" style="width:640px;height:340px;display:grid;grid-template-columns:200px 200px 200px;gap:20px;font-size:10px">
<Chart id="h" orient="horizontal" stack="normal" data-labels="value" legend="right" format="0.0" style="height:160px"><Labels>A|B</Labels><Series name="X">1 2</Series><Series name="Y">3 4</Series></Chart>
<Chart id="combo" title="T" min="0" max="10" step="5" grid="false" smooth="true" markers="true" style="height:160px"><Labels>A|B|C</Labels><Series name="X">1 2 3</Series><Series name="Y" type="line" color="#111111">3 1 2</Series></Chart>
<Chart id="area" type="area" stack="percent" style="height:160px"><Labels>A|B</Labels><Series name="X">1 2</Series><Series name="Y">3 4</Series></Chart>
<Chart id="ring" type="doughnut" data-labels="percent" style="height:160px;chart-colors:#FF0000 #00FF00"><Labels>A|B|C</Labels><Series name="X">1 2 3</Series></Chart>
<Chart id="xy" type="scatter" data-labels="value" style="height:160px;background:#F1F5F9"><Labels>1|2.5|4</Labels><Series name="X">3 5 4</Series></Chart>
</Box>"##;
    let (_, r, s, b) = compile(&doc(body));
    let parts = zip_read(&b);
    let part =
        |n: usize| String::from_utf8(parts[&format!("ppt/charts/chart{n}.xml")].clone()).unwrap();
    for (n, native) in [
        (1, r#"<c:barDir val="bar"/><c:grouping val="stacked"/>"#),
        (1, r#"<c:orientation val="maxMin"/>"#),
        (1, r#"<c:numFmt formatCode="0.0" sourceLinked="0"/>"#),
        (1, r#"<c:legendPos val="r"/>"#),
        (
            2,
            r#"<c:barChart><c:barDir val="col"/><c:grouping val="clustered"/>"#,
        ),
        (2, r#"<c:smooth val="1"/>"#),
        (2, r#"<c:symbol val="circle"/>"#),
        (2, r#"<c:max val="10"/><c:min val="0"/>"#),
        (2, r#"<c:majorUnit val="5"/>"#),
        (2, "<c:title>"),
        (3, r#"<c:areaChart><c:grouping val="percentStacked"/>"#),
        (4, r#"<c:holeSize val="50"/>"#),
        (4, r#"<c:showPercent val="1"/>"#),
        (5, "<c:xVal>"),
        (5, r#"<c:layoutTarget val="inner"/>"#),
    ] {
        assert!(part(n).contains(native), "chart{n}: {native}");
    }
    assert!(!part(2).contains("<c:majorGridlines>"));
    // chart-colors cycles: the third slice takes the first color again.
    assert_eq!(part(4).matches(r#"<a:srgbClr val="FF0000">"#).count(), 2);
    let imported = import::import_pptx(&b).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    assert!(!again.has_errors(), "{:?}", again.diagnostics);
    assert_eq!(
        render::render_png(&again, 0, &r, 1.0).unwrap(),
        render::render_png(&s, 0, &r, 1.0).unwrap(),
        "export → import must reproduce the same page"
    );
}
#[test]
fn chart_options_that_do_not_apply_are_errors() {
    for chart in [
        r#"<Chart id="c" type="pie"><Labels>A</Labels><Series name="X">1</Series><Series name="Y">1</Series></Chart>"#,
        r#"<Chart id="c" type="line" orient="horizontal"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" data-labels="percent"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" type="line" stack="normal"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" type="pie"><Labels>A|B</Labels><Series name="X">1 -1</Series></Chart>"#,
        r#"<Chart id="c" type="scatter"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" format="yyyy"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" smooth="true"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" type="pie" min="0"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
    ] {
        assert!(parse(&doc(chart)).is_err(), "{chart}");
    }
}
#[test]
fn spotlight_bars_token_colors_and_target_reference_lines_work() {
    let source = r##"<Deck width="640px" height="360px" font-family="DejaVu Sans">
      <Token name="muted" value="#B4AEA3"/>
      <Token name="accent" value="#B53E1E"/>
      <Slide id="p" background="#FFFFFF">
        <Chart id="spotlight" type="bar" data-labels="value" grid="false" target="60" target-label="Target 60%" target-color="var(--accent)" format="0&quot;%&quot;" style="position:absolute;left:24px;top:24px;width:592px;height:312px;font-size:14px;color:#57606A">
          <Labels>Q1|Q2|Q3|Q4</Labels>
          <Series name="Retention" colors="var(--muted) var(--muted) var(--muted) var(--accent)">28 39 51 74</Series>
        </Chart>
      </Slide>
    </Deck>"##;
    let (_, r, s, pptx) = compile(source);
    assert!(!s.has_errors(), "{:?}", s.diagnostics);
    let Draw::Chart { primitives, .. } = &s.pages[0].items[0].kind else {
        panic!("expected a chart");
    };
    assert!(primitives.iter().any(|p| p.id.ends_with("/target/line")));
    assert!(primitives.iter().any(|p| p.id.ends_with("/target/label")));
    let parts = zip_read(&pptx);
    let chart_xml = String::from_utf8(parts["ppt/charts/chart1.xml"].clone()).unwrap();
    assert!(chart_xml.contains(r#"<c:dPt><c:idx val="3"/>"#));
    assert!(chart_xml.contains(r#"<a:srgbClr val="B53E1E">"#));
    let slide_xml = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    assert!(slide_xml.contains("Target 60%"));
    assert!(slide_xml.contains(r#"<a:prstDash val="dash"/>"#));
    // Verify per-bar colors round-trip cleanly on a chart without overlay target shapes.
    let bar_only = r##"<Deck width="640px" height="360px" font-family="DejaVu Sans">
      <Token name="muted" value="#B4AEA3"/>
      <Token name="accent" value="#B53E1E"/>
      <Slide id="p" background="#FFFFFF">
        <Chart id="spot" type="bar" style="position:absolute;left:24px;top:24px;width:592px;height:312px;font-size:14px">
          <Labels>A|B|C</Labels>
          <Series name="S" colors="var(--muted) var(--muted) var(--accent)">10 20 35</Series>
        </Chart>
      </Slide>
    </Deck>"##;
    let (_, r2, s2, b2) = compile(bar_only);
    let imported = import::import_pptx(&b2).unwrap();
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r2).unwrap();
    assert_eq!(
        render::render_png(&again, 0, &r2, 1.0).unwrap(),
        render::render_png(&s2, 0, &r2, 1.0).unwrap()
    );
    // Reject invalid target usage on pie/doughnut or label without target.
    for bad in [
        r#"<Chart id="c" type="pie" target="50"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
        r#"<Chart id="c" target-label="Goal"><Labels>A</Labels><Series name="X">1</Series></Chart>"#,
    ] {
        assert!(parse(&doc(bad)).is_err(), "{bad}");
    }
    let _ = render::render_png(&s, 0, &r, 1.0).unwrap();
}
#[test]
fn slide_show_is_native_and_round_trips() {
    let source = r##"<Deck width="640px" height="360px" font-family="DejaVu Sans" transition="fade"><Slide id="p" type="cover" transition="push up fast"><Box id="row" style="width:600px;height:120px;display:flex;gap:20px"><Text id="a" style="width:180px;height:80px;background:#2563EB;padding:8px;font-size:16px;line-height:24px">One</Text><Shape id="b" shape="ellipse" style="width:80px;height:80px;background:#DC2626"/><Group id="g" style="width:120px;height:80px"><Shape id="c" style="width:60px;height:60px;background:#16A34A"/></Group></Box>
<Animate target="a" effect="fly-in" direction="left" duration="0.8s" easing="ease-out"/>
<Animate target="b" effect="fill-color" color="#F59E0B" trigger="with-previous"/>
<Animate target="c" effect="motion-path" path="M 0 0 L 40 20" trigger="after-previous" delay="100ms"/>
<Animate target="a" effect="fade-out"/>
<Notes>
  First point.
  Second point.
</Notes></Slide></Deck>"##;
    let (_, r, s, b) = compile(source);
    let parts = zip_read(&b);
    let slide = String::from_utf8(parts["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"<p:transition spd="fast"><p:push dir="u"/></p:transition>"#,
        r#"presetID="2" presetClass="entr" presetSubtype="2" decel="50000""#,
        r#"nodeType="clickEffect""#,
        r#"presetClass="emph""#,
        r#"<p:animMotion origin="layout" path="M 0 0 L 0.0625 0.055555556 E""#,
        r#"presetClass="exit""#,
        "<p:bldP spid=",
    ] {
        assert!(slide.contains(native), "{native}");
    }
    // The text and its painted box play the same effect together.
    assert_eq!(
        slide.matches(r#"presetID="2" presetClass="entr""#).count(),
        2
    );
    let notes = String::from_utf8(parts["ppt/notesSlides/notesSlide1.xml"].clone()).unwrap();
    assert!(notes.contains("<a:t>Second point.</a:t>"));
    assert!(
        String::from_utf8_lossy(&parts["ppt/slideLayouts/slideLayout2.xml"])
            .contains(r#"type="title""#)
    );
    let steps = show::steps(&s.pages[0].show);
    assert_eq!(steps.len(), 3);
    assert!(steps[0]["a"].hidden && !steps[1].contains_key("a") && steps[2]["a"].hidden);
    assert_eq!(steps[1]["c"].offset, (40.0, 20.0));
    let imported = import::import_pptx(&b).unwrap();
    assert!(
        imported
            .snapshot
            .losses
            .iter()
            .all(|l| l.reason.contains("group")),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    let page = &again.pages[0].show;
    assert_eq!(page.notes, ["First point.", "Second point."]);
    assert_eq!(page.page_type, Some(PageType::Cover));
    assert_eq!(page.transition, s.pages[0].show.transition);
    let looks = show::steps(page);
    assert_eq!(looks.len(), 3);
    for (k, step) in steps.iter().enumerate() {
        assert_eq!(
            render::render_png_step(&again, 0, &r, 1.0, &looks[k]).unwrap(),
            render::render_png_step(&s, 0, &r, 1.0, step).unwrap(),
            "step {k}"
        );
    }
}
#[test]
fn animations_that_cannot_play_are_errors() {
    for (body, message) in [
        (
            r#"<Animate target="nope" effect="fade-in"/>"#,
            "not an element",
        ),
        (r#"<Animate target="box" effect="fade-in"/>"#, "use a Group"),
        (r#"<Animate target="t" effect="fill-color"/>"#, "color"),
        (
            r#"<Animate target="t" effect="fade-in" direction="left"/>"#,
            "direction",
        ),
        (
            r#"<Animate target="t" effect="appear" duration="1s"/>"#,
            "instant",
        ),
        (
            r#"<Animate target="t" effect="float-in" direction="left"/>"#,
            "up or down",
        ),
        (
            r#"<Animate target="t" effect="motion-path" path="M 10 0 L 20 0"/>"#,
            "M 0 0",
        ),
        (
            r#"<Animate target="t" effect="fade-in" duration="500"/>"#,
            "500ms",
        ),
        (r#"<Notes>a</Notes><Notes>b</Notes>"#, "one <Notes>"),
    ] {
        let source = doc(&format!(
            r#"<Box id="box" style="width:100px;height:50px"><Text id="t" style="height:40px">x</Text></Box>{body}"#
        ));
        let error = parse(&source).unwrap_err().to_string();
        assert!(error.contains(message), "{body}: {error}");
    }
    assert!(
        parse(
            &doc(r#"<Text id="t" style="height:40px">x</Text>"#).replace(
                r#"<Slide id="p">"#,
                r#"<Slide id="p" transition="fade left">"#
            )
        )
        .is_err()
    );
}
#[test]
fn vertical_distributed_gradient_and_shadowed_text_round_trip() {
    let body = r##"<Box id="row" style="width:600px;height:220px;display:flex;gap:20px"><Text id="v" style="width:80px;height:200px;writing-mode:vertical-rl;font-size:20px;line-height:30px">Vertical text</Text><Box id="col" style="width:400px;display:flex;flex-direction:column;gap:12px"><Text id="d" style="height:30px;text-align:distribute;font-size:20px;line-height:30px">abc</Text><Text id="g" style="height:40px;font-size:28px;line-height:36px;color:linear-gradient(90deg, #FF0000, #0000FF);text-shadow:2px 2px 4px #00000080">Gradient</Text><Text id="f" style="height:30px;font-family:'DejaVu Sans', 'DejaVu Sans';font-size:20px;line-height:30px">Fonts</Text></Box></Box>"##;
    let (_, r, s, b) = compile(&doc(body));
    let item = |id: &str| s.pages[0].items.iter().find(|i| i.id == id).unwrap();
    let Draw::Text { glyphs, .. } = &item("v").kind else {
        panic!()
    };
    // Latin turns sideways and runs down the column.
    assert!(glyphs.iter().all(|g| g.sideways));
    assert!(glyphs.windows(2).all(|w| w[1].y >= w[0].y));
    let Draw::Text { glyphs, .. } = &item("d").kind else {
        panic!()
    };
    let last = glyphs.last().unwrap();
    assert!((last.x + last.advance - item("d").rect.right()).abs() < 1.0);
    let slide = String::from_utf8(zip_read(&b)["ppt/slides/slide1.xml"].clone()).unwrap();
    for native in [
        r#"vert="eaVert""#,
        r#"algn="dist""#,
        "<a:rPr lang=\"zh-CN\" sz=\"2100\" b=\"0\" i=\"0\"><a:gradFill",
        "<a:outerShdw",
    ] {
        assert!(slide.contains(native), "{native}");
    }
    let imported = import::import_pptx(&b).unwrap();
    assert!(
        imported.snapshot.losses.is_empty(),
        "{:?}",
        imported.snapshot.losses
    );
    let again = layout(&parse_files("deck.xml", &imported.files).unwrap(), &r).unwrap();
    assert_eq!(
        render::render_png(&again, 0, &r, 1.0).unwrap(),
        render::render_png(&s, 0, &r, 1.0).unwrap(),
        "export → import must reproduce the same page"
    );
}
#[test]
fn text_options_that_cannot_render_are_errors() {
    for (text, message) in [
        (
            r#"<Text id="t" style="height:40px;font-family:'DejaVu Sans', Missing">x</Text>"#,
            "font face not supplied: Missing",
        ),
        (
            r#"<Text id="t" style="height:40px;color:linear-gradient(90deg, #FF0000, #0000FF)">a<Span style="color:#00FF00">b</Span></Text>"#,
            "whole Text",
        ),
        (
            r#"<Text id="t" style="height:40px;writing-mode:sideways">x</Text>"#,
            "writing-mode",
        ),
        (
            r#"<Text id="t" style="height:40px;box-shadow:2px 2px #000000">x</Text>"#,
            "text-shadow",
        ),
        (
            r#"<Text id="t" style="width:60px;height:200px;writing-mode:vertical-rl;text-decoration:underline">x</Text>"#,
            "vertical text",
        ),
    ] {
        let error = layout(&parse(&doc(text)).unwrap(), &resources())
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(error.contains(message), "{text}: {error}");
    }
}
#[test]
fn images_are_resources_and_stay_images() {
    let mut r = resources();
    let image = image::RgbaImage::from_pixel(40, 20, image::Rgba([9, 168, 143, 255]));
    let mut b = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut b, image::ImageFormat::Png)
        .unwrap();
    r.images.insert("image".into(), b.into_inner());
    let d=parse(&doc(r#"<Image id="i" src="image" style="width:200px;height:100px;opacity:0.5;object-fit:cover"/>"#)).unwrap();
    let s = layout(&d, &r).unwrap();
    assert!(render::render_pdf(&s, &r).is_ok());
    let png = render::render_png(&s, 0, &r, 1.0).unwrap();
    let pixel = image::load_from_memory(&png).unwrap().to_rgba8()[(50, 50)];
    assert!(pixel[0] > 120 && pixel[1] > 200);
    let ppt = export_pptx(&s, &r, "image").unwrap();
    assert!(zip_read(&ppt).contains_key("ppt/media/image1.png"));
    assert!(
        inspect_pptx(&ppt)
            .unwrap()
            .objects
            .iter()
            .any(|o| o.kind == "pic")
    );
}
#[test]
fn pptx_keeps_original_jpeg_bytes_in_one_media_part() {
    let mut r = resources();
    let mut jpeg = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        40,
        20,
        image::Rgb([9, 168, 143]),
    ))
    .write_to(&mut jpeg, image::ImageFormat::Jpeg)
    .unwrap();
    let jpeg = jpeg.into_inner();
    r.images.insert("photo".into(), jpeg.clone());
    let d = parse(&doc(r#"<Image id="a" src="photo" style="width:80px;height:40px"/><Image id="b" src="photo" style="width:80px;height:40px"/>"#)).unwrap();
    let s = layout(&d, &r).unwrap();
    let parts = zip_read(&export_pptx(&s, &r, "jpeg").unwrap());
    assert_eq!(parts["ppt/media/image1.jpeg"], jpeg);
    assert_eq!(
        parts.keys().filter(|k| k.starts_with("ppt/media/")).count(),
        1
    );
}
#[test]
fn zip_paths_and_xml_entities_are_rejected() {
    let (_, _, _, b) = compile(&simple());
    let mut p = zip_read(&b);
    p.insert("../escape".into(), vec![1]);
    assert!(inspect_pptx(&zip_write(&p)).is_err());
    p.remove("../escape");
    p.insert(
        "bad.xml".into(),
        b"<!DOCTYPE root [<!ENTITY x 'x'>]><root>&x;</root>".to_vec(),
    );
    assert!(inspect_pptx(&zip_write(&p)).is_err());
}
#[test]
fn unknown_animation_is_in_inventory_and_blocks_rebuild() {
    let (base, d, r, p) = base();
    let mut external = p.clone();
    external
        .inventory
        .insert("ppt/slides/slide1.xml#timing".into(), "animation".into());
    external.digest = "edited".into();
    let diff = baseline::review(&base, &d, &r, Some(&external), &p).unwrap();
    assert!(
        diff.changes
            .iter()
            .any(|c| c.status == "package_changed" && c.blocking)
    );
}
#[test]
fn imported_unmodeled_content_blocks_even_without_external_change() {
    let (mut base, d, r, p) = base();
    base.imported = true;
    base.native.losses.push(import::Loss {
        page: "p".into(),
        object: "notes".into(),
        reason: "notes not reconstructed".into(),
    });
    let diff = baseline::review(&base, &d, &r, None, &p).unwrap();
    assert!(!diff.external_checked);
    assert!(
        diff.changes
            .iter()
            .any(|c| c.status == "unmodeled" && c.blocking)
    );
}
#[test]
fn three_way_changes_and_source_derived_geometry() {
    let (base, mut d, r, p) = base();
    assert!(
        baseline::review(&base, &d, &r, Some(&p), &p)
            .unwrap()
            .changes
            .is_empty()
    );
    let mut e = p.clone();
    e.objects[0].text = "external".into();
    e.digest = "edit".into();
    let diff = baseline::review(&base, &d, &r, Some(&e), &p).unwrap();
    assert!(
        diff.changes
            .iter()
            .any(|c| c.status == "external_unresolved")
    );
    let mut planned = p.clone();
    planned.objects[0].text = "source".into();
    assert!(
        baseline::review(&base, &d, &r, Some(&e), &planned)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.status == "conflict")
    );
    planned.objects[0].text = "external".into();
    assert!(
        baseline::review(&base, &d, &r, Some(&e), &planned)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.status == "adopted")
    );
    let mut planned = p.clone();
    let i = planned
        .objects
        .iter()
        .position(|o| o.name == "d:body")
        .unwrap();
    planned.objects[i].geometry[1] += 100;
    d.slides[0].nodes[0].children[0]
        .style
        .insert("height".into(), "100px".into());
    assert!(
        baseline::review(&base, &d, &r, Some(&p), &planned)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.status == "derived_change")
    );
}
#[test]
fn duplicates_renames_and_native_detail_changes_do_not_pass_as_clean() {
    let (base, d, r, p) = base();
    let mut e = p.clone();
    e.objects.push(e.objects[0].clone());
    assert!(
        baseline::review(&base, &d, &r, Some(&e), &p)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.status == "ambiguous")
    );
    e = p.clone();
    e.objects[0].name = "renamed".into();
    assert!(
        !baseline::review(&base, &d, &r, Some(&e), &p)
            .unwrap()
            .unresolved(None)
            .unwrap()
            .is_empty()
    );
    e = p.clone();
    e.objects[0].native_digest = "inline-run-color-edited".into();
    assert!(
        baseline::review(&base, &d, &r, Some(&e), &p)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.property == "nativeDetail" && c.blocking)
    );
}
#[test]
fn external_deletion_and_source_deletion_of_external_edit_block() {
    let (base, d, r, p) = base();
    let mut e = p.clone();
    e.objects.remove(0);
    assert!(
        !baseline::review(&base, &d, &r, Some(&e), &p)
            .unwrap()
            .unresolved(None)
            .unwrap()
            .is_empty()
    );
    let mut e = p.clone();
    e.objects[0].text = "edited".into();
    let mut planned = p.clone();
    planned.objects.remove(0);
    assert!(
        baseline::review(&base, &d, &r, Some(&e), &planned)
            .unwrap()
            .changes
            .iter()
            .any(|c| c.status == "conflict")
    );
}
#[test]
fn decisions_bind_every_input_and_never_override_invalid_layout() {
    let (base, d, r, p) = base();
    let mut e = p.clone();
    e.objects[0].text = "external".into();
    e.digest = "edited".into();
    let review = baseline::review(&base, &d, &r, Some(&e), &p).unwrap();
    let accept = Acceptance {
        diff_id: review.diff_id.clone(),
        items: review
            .changes
            .iter()
            .filter(|c| c.blocking)
            .map(|c| {
                (
                    c.id.clone(),
                    "Rebuild as a separate static deck; external edit intentionally discarded"
                        .into(),
                )
            })
            .collect(),
    };
    assert!(review.unresolved(Some(&accept)).unwrap().is_empty());
    e.digest = "another-file-version".into();
    let next = baseline::review(&base, &d, &r, Some(&e), &p).unwrap();
    assert!(next.unresolved(Some(&accept)).is_err());
}
#[test]
fn font_profile_drift_requires_review() {
    let (base, d, mut r, p) = base();
    r.fonts.pop();
    let diff = baseline::review(&base, &d, &r, Some(&p), &p).unwrap();
    assert!(
        diff.changes
            .iter()
            .any(|c| c.status == "engine_drift" && c.blocking)
    );
}
