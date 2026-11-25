//! Bounded OOXML writer. Text and data charts are real Office objects.
use crate::model::*;
use crate::render::Command;
use std::{
    collections::BTreeMap,
    io::{Cursor, Write},
};

pub(crate) const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
pub(crate) const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
pub(crate) const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const C: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const PRES: &str = "application/vnd.openxmlformats-officedocument.presentationml.";

pub(crate) struct Package {
    pub entries: BTreeMap<String, Vec<u8>>,
    types: BTreeMap<String, String>,
}
impl Package {
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            types: BTreeMap::new(),
        }
    }
    pub fn text(&mut self, path: &str, body: String, content_type: &str) {
        self.bytes(
            path,
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>{body}")
                .into_bytes(),
            content_type,
        );
    }
    pub fn bytes(&mut self, path: &str, bytes: Vec<u8>, content_type: &str) {
        self.entries.insert(path.into(), bytes);
        self.types.insert(path.into(), content_type.into());
    }
    pub fn relationships(&mut self, path: &str, rels: &[(String, String, String)]) {
        let body = rels
            .iter()
            .map(|(id, ty, target)| {
                format!(
                    "<Relationship Id=\"{}\" Type=\"{}\" Target=\"{}\"{}/>",
                    xml(id),
                    xml(ty),
                    xml(target),
                    if ty.ends_with("/hyperlink") {
                        " TargetMode=\"External\""
                    } else {
                        ""
                    }
                )
            })
            .collect::<String>();
        self.text(
            path,
            format!("<Relationships xmlns=\"{REL}\">{body}</Relationships>"),
            "application/vnd.openxmlformats-package.relationships+xml",
        );
    }
    pub fn finish(mut self) -> Result<Vec<u8>> {
        let overrides = self
            .types
            .iter()
            .filter(|(p, _)| !p.ends_with(".rels"))
            .map(|(p, t)| {
                format!(
                    "<Override PartName=\"/{}\" ContentType=\"{}\"/>",
                    xml(p),
                    xml(t)
                )
            })
            .collect::<String>();
        let ct = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>{overrides}</Types>"
        );
        self.entries
            .insert("[Content_Types].xml".into(), ct.into_bytes());
        zip_entries(&self.entries)
    }
}
pub(crate) fn zip_entries(entries: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    for (path, bytes) in entries {
        writer.start_file(path, options)?;
        writer.write_all(bytes)?;
    }
    Ok(writer.finish()?.into_inner())
}
pub(crate) fn emu(v: f32) -> i64 {
    (f64::from(v) * EMU_PER_PX).round() as i64
}
fn color(c: Color, opacity: f32) -> String {
    format!(
        "<a:srgbClr val=\"{}\"><a:alpha val=\"{}\"/></a:srgbClr>",
        c.hex(),
        (c.3 as f32 / 255.0 * opacity * 100000.0).round() as u32
    )
}
pub(crate) fn fill(c: Color, opacity: f32) -> String {
    if c.3 == 0 {
        "<a:noFill/>".into()
    } else {
        format!("<a:solidFill>{}</a:solidFill>", color(c, opacity))
    }
}
fn item_fill(item: &Item) -> String {
    match &item.gradient {
        Some(g) => gradient_fill(g, item.opacity),
        None => fill(item.fill, item.opacity),
    }
}
fn gradient_fill(g: &Gradient, opacity: f32) -> String {
    let stops = g
        .stops
        .iter()
        .map(|(at, c)| {
            format!(
                "<a:gs pos=\"{}\">{}</a:gs>",
                (at * 100000.0).round() as u32,
                color(*c, opacity)
            )
        })
        .collect::<String>();
    let shade = if g.radial {
        "<a:path path=\"circle\"><a:fillToRect l=\"50000\" t=\"50000\" r=\"50000\" b=\"50000\"/></a:path>".into()
    } else {
        // DrawingML measures from "to right", CSS from "to top".
        format!(
            "<a:lin ang=\"{}\" scaled=\"0\"/>",
            ((g.angle - 90.0).rem_euclid(360.0) * 60000.0).round() as u32
        )
    };
    format!("<a:gradFill rotWithShape=\"1\"><a:gsLst>{stops}</a:gsLst>{shade}</a:gradFill>")
}
fn stroke(item: &Item) -> String {
    if item.stroke_width <= 0.0 {
        return "<a:ln><a:noFill/></a:ln>".into();
    }
    let dash = match item.dash {
        Dash::Solid => "solid",
        Dash::Dashed => "dash",
        Dash::Dotted => "sysDot",
    };
    let ends = ["headEnd", "tailEnd"]
        .iter()
        .zip(item.markers)
        .filter_map(|(tag, marker)| {
            let kind = match marker? {
                Marker::Arrow => "triangle",
                Marker::Stealth => "stealth",
                Marker::Diamond => "diamond",
                Marker::Oval => "oval",
            };
            Some(format!("<a:{tag} type=\"{kind}\" w=\"med\" len=\"med\"/>"))
        })
        .collect::<String>();
    let cap = match item.line_cap {
        LineCap::Butt => "",
        LineCap::Round => " cap=\"rnd\"",
        LineCap::Square => " cap=\"sq\"",
    };
    let join = match item.line_join {
        LineJoin::Miter => "",
        LineJoin::Round => "<a:round/>",
        LineJoin::Bevel => "<a:bevel/>",
    };
    format!(
        "<a:ln w=\"{}\"{cap}>{}<a:prstDash val=\"{dash}\"/>{join}{ends}</a:ln>",
        emu(item.stroke_width),
        fill(item.stroke, item.opacity)
    )
}
/// Outer shadow; DrawingML gives distance and direction instead of x/y offsets.
fn effects(item: &Item) -> String {
    let Some(s) = item.shadow else {
        return String::new();
    };
    let dir = (s.dy.atan2(s.dx).to_degrees().rem_euclid(360.0) * 60000.0).round() as u32;
    format!(
        "<a:effectLst><a:outerShdw blurRad=\"{}\" dist=\"{}\" dir=\"{dir}\" algn=\"ctr\" rotWithShape=\"0\">{}</a:outerShdw></a:effectLst>",
        emu(s.blur),
        emu(s.dx.hypot(s.dy)),
        color(s.color, item.opacity)
    )
}
fn xfrm(r: Rect, t: Turn) -> String {
    let mut attrs = String::new();
    if t.rotate != 0.0 {
        attrs.push_str(&format!(" rot=\"{}\"", (t.rotate * 60000.0).round() as u32));
    }
    if t.flip_x {
        attrs.push_str(" flipH=\"1\"");
    }
    if t.flip_y {
        attrs.push_str(" flipV=\"1\"");
    }
    format!(
        "<a:xfrm{attrs}><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm>",
        emu(r.x),
        emu(r.y),
        emu(r.width),
        emu(r.height)
    )
}
fn off_ext(r: Rect) -> String {
    format!(
        "<a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/>",
        emu(r.x),
        emu(r.y),
        emu(r.width),
        emu(r.height)
    )
}
fn nv(id: u32, name: &str, tx: bool) -> String {
    format!(
        "<p:nvSpPr><p:cNvPr id=\"{id}\" name=\"d:{}\"/><p:cNvSpPr{} /><p:nvPr/></p:nvSpPr>",
        xml(name),
        if tx { " txBox=\"1\"" } else { "" }
    )
}

pub fn export_pptx(scene: &Scene, resources: &Resources, export_id: &str) -> Result<Vec<u8>> {
    if scene.has_errors() {
        return Err(invalid("cannot export scene with error diagnostics"));
    }
    if export_id.is_empty() || export_id.len() > 200 {
        return Err(invalid("invalid export id"));
    }
    let mut pkg = Package::new();
    let mut pres_rels = vec![(
        "rMaster".into(),
        format!("{R}/slideMaster"),
        "slideMasters/slideMaster1.xml".into(),
    )];
    let mut slides = String::new();
    let mut shared = Shared {
        resources,
        media: Media::new(),
        charts: 0,
    };
    // Layouts: the blank one, then one per page type in use.
    let mut layouts = vec![None];
    for page in &scene.pages {
        if !layouts.contains(&page.show.page_type) {
            layouts.push(page.show.page_type);
        }
    }
    let mut notes = false;
    for (index, page) in scene.pages.iter().enumerate() {
        let n = index + 1;
        let layout = layouts
            .iter()
            .position(|l| *l == page.show.page_type)
            .unwrap_or(0)
            + 1;
        let mut rels = vec![(
            "rLayout".into(),
            format!("{R}/slideLayout"),
            format!("../slideLayouts/slideLayout{layout}.xml"),
        )];
        let background = match &page.background.kind {
            Draw::Image { src, fit, .. } => {
                let (rel, width, height) = image_rel(src, &mut pkg, &mut rels, &mut shared)?;
                let (_, crop) = fitted(page.background.rect, width, height, *fit);
                format!(
                    "<a:blipFill dpi=\"0\" rotWithShape=\"1\"><a:blip r:embed=\"{rel}\"/>{crop}<a:stretch><a:fillRect/></a:stretch></a:blipFill>"
                )
            }
            _ => item_fill(&page.background),
        };
        let mut id = 2u32;
        let mut body = String::new();
        // Element id -> (shape id, whether PowerPoint lists it as a built p:sp), for animations.
        let mut shapes = BTreeMap::new();
        let mut shape = |item: &Item, first: u32, next: u32| {
            if next > first {
                let sp = !matches!(
                    item.kind,
                    Draw::Image { .. } | Draw::Table { .. } | Draw::Chart { .. } | Draw::Group
                );
                let id = item.id.strip_suffix("::background").unwrap_or(&item.id);
                shapes
                    .entry(id.to_owned())
                    .or_insert_with(Vec::new)
                    .push((first, sp));
            }
        };
        for item in page.items.iter().filter(|i| i.group.is_none()) {
            if matches!(item.kind, Draw::Group) {
                let gid = id;
                id += 1;
                shape(item, gid, id);
                let r = item.rect;
                body.push_str(&format!("<p:grpSp><p:nvGrpSpPr><p:cNvPr id=\"{gid}\" name=\"d:{}\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm>{}<a:chOff x=\"{}\" y=\"{}\"/><a:chExt cx=\"{}\" cy=\"{}\"/></a:xfrm></p:grpSpPr>",xml(&item.id),off_ext(r),emu(r.x),emu(r.y),emu(r.width),emu(r.height)));
                if item.fill.3 > 0 || item.stroke_width > 0.0 {
                    let mut bg = item.clone();
                    bg.id = format!("{}::background", item.id);
                    bg.kind = Draw::Box;
                    body.push_str(&write_item(&bg, &mut id, &mut pkg, &mut rels, &mut shared)?);
                }
                for child in page
                    .items
                    .iter()
                    .filter(|i| i.group.as_deref() == Some(&item.id))
                {
                    let first = id;
                    body.push_str(&write_item(
                        child,
                        &mut id,
                        &mut pkg,
                        &mut rels,
                        &mut shared,
                    )?);
                    shape(child, first, id);
                }
                body.push_str("</p:grpSp>");
            } else {
                let first = id;
                body.push_str(&write_item(
                    item,
                    &mut id,
                    &mut pkg,
                    &mut rels,
                    &mut shared,
                )?);
                shape(item, first, id);
            }
        }
        let show = &page.show;
        let timing = crate::show::timing(show, &shapes, (scene.width, scene.height))?;
        let transition = crate::show::transition_xml(show.transition.as_ref());
        if !show.notes.is_empty() {
            notes = true;
            pkg.text(
                &format!("ppt/notesSlides/notesSlide{n}.xml"),
                crate::show::notes_xml(&show.notes, P, A, R),
                &format!("{PRES}notesSlide+xml"),
            );
            pkg.relationships(
                &format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"),
                &[
                    (
                        "rMaster".into(),
                        format!("{R}/notesMaster"),
                        "../notesMasters/notesMaster1.xml".into(),
                    ),
                    (
                        "rSlide".into(),
                        format!("{R}/slide"),
                        format!("../slides/slide{n}.xml"),
                    ),
                ],
            );
            rels.push((
                "rNotes".into(),
                format!("{R}/notesSlide"),
                format!("../notesSlides/notesSlide{n}.xml"),
            ));
        }
        let slide = format!(
            "<p:sld xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:cSld name=\"{}\"><p:bg><p:bgPr>{}<a:effectLst/></p:bgPr></p:bg><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>{body}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr>{transition}{timing}</p:sld>",
            xml(&page.id),
            background
        );
        pkg.text(
            &format!("ppt/slides/slide{n}.xml"),
            slide,
            &format!("{PRES}slide+xml"),
        );
        pkg.relationships(&format!("ppt/slides/_rels/slide{n}.xml.rels"), &rels);
        pres_rels.push((
            format!("rSlide{n}"),
            format!("{R}/slide"),
            format!("slides/slide{n}.xml"),
        ));
        slides.push_str(&format!("<p:sldId id=\"{}\" r:id=\"rSlide{n}\"/>", 255 + n));
    }
    let notes_list = if notes {
        pres_rels.push((
            "rNotesMaster".into(),
            format!("{R}/notesMaster"),
            "notesMasters/notesMaster1.xml".into(),
        ));
        "<p:notesMasterIdLst><p:notesMasterId r:id=\"rNotesMaster\"/></p:notesMasterIdLst>"
    } else {
        ""
    };
    pkg.text("ppt/presentation.xml",format!("<p:presentation xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rMaster\"/></p:sldMasterIdLst>{notes_list}<p:sldIdLst>{slides}</p:sldIdLst><p:sldSz cx=\"{}\" cy=\"{}\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>",emu(scene.width),emu(scene.height)),&format!("{PRES}presentation.main+xml"));
    pkg.relationships("ppt/_rels/presentation.xml.rels", &pres_rels);
    pkg.relationships("_rels/.rels",&[("rOffice".into(),format!("{R}/officeDocument"),"ppt/presentation.xml".into()),("rCore".into(),"http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties".into(),"docProps/core.xml".into()),("rCustom".into(),format!("{R}/custom-properties"),"docProps/custom.xml".into())]);
    pkg.text("docProps/core.xml",format!("<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>SlideShuttle</dc:creator></cp:coreProperties>",xml(&scene.title)),"application/vnd.openxmlformats-package.core-properties+xml");
    pkg.text("docProps/custom.xml",format!("<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/custom-properties\" xmlns:vt=\"http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes\"><property fmtid=\"{{D5CDD505-2E9C-101B-9397-08002B2CF9AE}}\" pid=\"2\" name=\"slideShuttleExportId\"><vt:lpwstr>{}</vt:lpwstr></property></Properties>",xml(export_id)),"application/vnd.openxmlformats-officedocument.custom-properties+xml");
    let family = scene
        .pages
        .iter()
        .flat_map(|p| &p.items)
        .next()
        .map(|i| i.text_style.family.as_str())
        .unwrap_or("Noto Sans CJK SC");
    skeleton(&mut pkg, family, &layouts);
    if notes {
        notes_master(&mut pkg);
    }
    pkg.finish()
}

/// Resource key -> (media part name, pixel width, pixel height); one part per image.
type Media = BTreeMap<String, (String, u32, u32)>;
/// Package-wide state shared by every slide: images are stored once, charts numbered globally.
struct Shared<'a> {
    resources: &'a Resources,
    media: Media,
    charts: usize,
}
/// Keep the original PNG/JPEG bytes unless an EXIF rotation would make viewers that
/// honour it disagree with our unrotated pixels. Decoding also validates the image.
fn media_part(bytes: &[u8]) -> Result<(Vec<u8>, &'static str, u32, u32)> {
    use image::{ImageDecoder, ImageFormat, metadata::Orientation};
    let reader = crate::render::image_reader(bytes)?;
    let format = reader.format();
    let mut decoder = reader.into_decoder().map_err(|e| invalid(e.to_string()))?;
    let upright =
        decoder.orientation().map_err(|e| invalid(e.to_string()))? == Orientation::NoTransforms;
    let image = image::DynamicImage::from_decoder(decoder)
        .map_err(|e| invalid(format!("invalid or excessive image: {e}")))?;
    let (width, height) = (image.width(), image.height());
    Ok(match format {
        Some(ImageFormat::Png) if upright => (bytes.to_vec(), "png", width, height),
        Some(ImageFormat::Jpeg) if upright => (bytes.to_vec(), "jpeg", width, height),
        _ => {
            let mut data = Cursor::new(Vec::new());
            image
                .write_to(&mut data, ImageFormat::Png)
                .map_err(|e| invalid(e.to_string()))?;
            (data.into_inner(), "png", width, height)
        }
    })
}
/// A relationship to the image's media part (written once per package), and its pixel size.
fn image_rel(
    src: &str,
    pkg: &mut Package,
    rels: &mut Vec<(String, String, String)>,
    shared: &mut Shared,
) -> Result<(String, f32, f32)> {
    if !shared.media.contains_key(src) {
        let bytes = shared
            .resources
            .images
            .get(src)
            .ok_or_else(|| invalid("missing PPTX image resource"))?;
        let (bytes, extension, width, height) = media_part(bytes)?;
        let name = format!("image{}.{extension}", shared.media.len() + 1);
        pkg.bytes(
            &format!("ppt/media/{name}"),
            bytes,
            &format!("image/{extension}"),
        );
        shared.media.insert(src.into(), (name, width, height));
    }
    let (name, width, height) = &shared.media[src];
    let rel = format!("rImage{}", rels.len());
    rels.push((
        rel.clone(),
        format!("{R}/image"),
        format!("../media/{name}"),
    ));
    Ok((rel, *width as f32, *height as f32))
}
/// The picture frame and source crop for an object-fit and object-position.
fn fitted(rect: Rect, width: f32, height: f32, fit: ImageFit) -> (Rect, String) {
    let ir = crate::render::image_rect(rect, width, height, fit);
    match fit.mode {
        FitMode::Cover => {
            let side = |cut: f32, whole: f32| (cut / whole * 100000.0).round() as i64;
            let (l, r) = (
                side(rect.x - ir.x, ir.width),
                side(ir.right() - rect.right(), ir.width),
            );
            let (t, b) = (
                side(rect.y - ir.y, ir.height),
                side(ir.bottom() - rect.bottom(), ir.height),
            );
            (
                rect,
                format!("<a:srcRect l=\"{l}\" r=\"{r}\" t=\"{t}\" b=\"{b}\"/>"),
            )
        }
        FitMode::Contain => (ir, String::new()),
        FitMode::Fill => (rect, String::new()),
    }
}
/// Preset geometry with adjust values; a rect with border-radius becomes roundRect.
fn geometry(shape: &ShapeKind, frame: Rect, radius: f32) -> String {
    let (name, adjust) = if shape.is("rect") && radius > 0.0 {
        let v = (radius / frame.width.min(frame.height).max(1.0) * 100000.0)
            .round()
            .min(50000.0) as i64;
        (
            "roundRect",
            format!("<a:gd name=\"adj\" fmla=\"val {v}\"/>"),
        )
    } else {
        (
            shape.preset.as_str(),
            crate::preset::adjust_names(&shape.preset)
                .iter()
                .zip(&shape.adjust)
                .map(|(n, v)| format!("<a:gd name=\"{n}\" fmla=\"val {}\"/>", v.round() as i64))
                .collect(),
        )
    };
    format!("<a:prstGeom prst=\"{name}\"><a:avLst>{adjust}</a:avLst></a:prstGeom>")
}
fn write_item(
    item: &Item,
    id: &mut u32,
    pkg: &mut Package,
    rels: &mut Vec<(String, String, String)>,
    shared: &mut Shared,
) -> Result<String> {
    if matches!(item.kind, Draw::Box) && item.fill.3 == 0 && item.stroke_width <= 0.0 {
        return Ok(String::new());
    }
    let ident = *id;
    *id += 1;
    Ok(match &item.kind {
        Draw::Text {
            paragraphs: content,
            export_wrap,
            anchor,
            vertical,
            ..
        } => format!(
            "<p:sp>{}<p:spPr>{}<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>{}{}{}</p:spPr><p:txBody><a:bodyPr{} wrap=\"{}\" lIns=\"0\" rIns=\"0\" tIns=\"0\" bIns=\"0\" anchor=\"{}\"><a:noAutofit/></a:bodyPr><a:lstStyle/>{}</p:txBody></p:sp>",
            nv(ident, &item.id, true),
            xfrm(item.rect, item.turn),
            item_fill(item),
            stroke(item),
            effects(item),
            if *vertical { " vert=\"eaVert\"" } else { "" },
            if *export_wrap { "square" } else { "none" },
            match anchor {
                VerticalAlign::Top => "t",
                VerticalAlign::Middle => "ctr",
                VerticalAlign::Bottom => "b",
            },
            paragraphs(content, &item.text_style, item.opacity, rels)?
        ),
        Draw::Image { src, fit, clip } => {
            let (rel, width, height) = image_rel(src, pkg, rels, shared)?;
            let (rect, crop) = fitted(item.rect, width, height, *fit);
            format!(
                "<p:pic><p:nvPicPr><p:cNvPr id=\"{ident}\" name=\"d:{}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{rel}\"><a:alphaModFix amt=\"{}\"/></a:blip>{crop}<a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr>{}{}<a:noFill/>{}{}</p:spPr></p:pic>",
                xml(&item.id),
                (item.opacity * 100000.0) as u32,
                xfrm(rect, item.turn),
                geometry(clip, rect, item.radius),
                stroke(item),
                effects(item)
            )
        }
        Draw::Icon(icon) => {
            let color = item.text_style.color;
            let paths = icon
                .paths
                .iter()
                .map(|p| (p.commands.as_slice(), p.fill, p.stroke))
                .collect::<Vec<_>>();
            let fills = icon.paths.iter().any(|p| p.fill);
            let line = if icon.paths.iter().any(|p| p.stroke) {
                format!(
                    "<a:ln w=\"{}\"{}>{}<a:prstDash val=\"solid\"/>{}</a:ln>",
                    emu(icon.stroke_width),
                    if icon.round { " cap=\"rnd\"" } else { "" },
                    fill(color, item.opacity),
                    if icon.round { "<a:round/>" } else { "" }
                )
            } else {
                "<a:ln><a:noFill/></a:ln>".into()
            };
            format!(
                "<p:sp>{}<p:spPr>{}{}{}{line}</p:spPr></p:sp>",
                nv(ident, &item.id, false),
                xfrm(item.rect, item.turn),
                custom_geometry(item.rect, &paths),
                if fills {
                    fill(color, item.opacity)
                } else {
                    "<a:noFill/>".into()
                }
            )
        }
        Draw::Table {
            grid,
            columns,
            rows,
            ..
        } => table(item, ident, (grid, columns, rows), rels)?,
        Draw::Chart {
            chart,
            axis,
            x_axis,
            plot,
            legend,
            title,
            primitives,
        } => {
            shared.charts += 1;
            let n = shared.charts;
            let rel = format!("rChart{n}");
            pkg.text(
                &format!("ppt/charts/chart{n}.xml"),
                crate::chart::part(
                    item,
                    chart,
                    axis.as_ref(),
                    x_axis.as_ref(),
                    *plot,
                    *legend,
                    *title,
                ),
                "application/vnd.openxmlformats-officedocument.drawingml.chart+xml",
            );
            pkg.bytes(
                &format!("ppt/embeddings/chart{n}.xlsx"),
                crate::chart::workbook(chart)?,
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            );
            pkg.relationships(
                &format!("ppt/charts/_rels/chart{n}.xml.rels"),
                &[(
                    "rData".into(),
                    format!("{R}/package"),
                    format!("../embeddings/chart{n}.xlsx"),
                )],
            );
            rels.push((
                rel.clone(),
                format!("{R}/chart"),
                format!("../charts/chart{n}.xml"),
            ));
            let mut out = format!(
                "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{ident}\" name=\"d:{}\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{}</p:xfrm><a:graphic><a:graphicData uri=\"{C}\"><c:chart xmlns:c=\"{C}\" r:id=\"{rel}\"/></a:graphicData></a:graphic></p:graphicFrame>",
                xml(&item.id),
                off_ext(item.rect)
            );
            // Export guided target reference line & label as editable native overlay shapes.
            for prim in primitives
                .iter()
                .filter(|p| p.id.ends_with("/target/line") || p.id.ends_with("/target/label"))
            {
                out.push_str(&write_item(prim, id, pkg, rels, shared)?);
            }
            out
        }
        Draw::Group => return Err(invalid("unexpected nested group")),
        _ => {
            let geom = if let Draw::Path { .. } = item.kind {
                custom_geometry(
                    item.rect,
                    &[(&crate::render::item_path(item)?, item.fill.3 > 0, true)],
                )
            } else {
                match &item.kind {
                    Draw::Shape(shape) => geometry(shape, item.rect, item.radius),
                    _ => geometry(&ShapeKind::default(), item.rect, item.radius),
                }
            };
            format!(
                "<p:sp>{}<p:spPr>{}{geom}{}{}{}</p:spPr></p:sp>",
                nv(ident, &item.id, false),
                xfrm(item.rect, item.turn),
                item_fill(item),
                stroke(item),
                effects(item)
            )
        }
    })
}

/// DrawingML paragraphs. Links add external relationships to `rels`.
pub(crate) fn paragraphs(
    content: &[Paragraph],
    base: &TextStyle,
    opacity: f32,
    rels: &mut Vec<(String, String, String)>,
) -> Result<String> {
    let mut out = String::new();
    for p in content {
        let mut style = base.clone();
        if let Some(align) = p.style.get("text-align") {
            style.align = keyword(align, "text-align")?;
        }
        let algn = match style.align {
            Align::Left => "l",
            Align::Center => "ctr",
            Align::Right => "r",
            Align::Justify => "just",
            Align::Distribute => "dist",
        };
        let before = p
            .style
            .get("margin-top")
            .map(|v| length_px(v))
            .transpose()?
            .unwrap_or(0.0);
        let mut runs = String::new();
        let mut first_run = None;
        for span in &p.spans {
            let mut ts = crate::text::text_style(&span.style, &style)?;
            ts.color.3 = (ts.color.3 as f32 * opacity).round() as u8;
            first_run.get_or_insert_with(|| ts.clone());
            let link = span.href.as_ref().map(|href| {
                let id = format!("rLink{}", rels.len());
                rels.push((id.clone(), format!("{R}/hyperlink"), href.clone()));
                id
            });
            for (i, part) in span.text.split('\n').enumerate() {
                if i > 0 {
                    runs.push_str("<a:br/>");
                }
                if !part.is_empty() {
                    runs.push_str(&format!(
                        "<a:r>{}<a:t xml:space=\"preserve\">{}</a:t></a:r>",
                        run_props(&ts, &span.style, link.as_deref())?,
                        xml(part)
                    ));
                }
            }
        }
        let first = first_run.unwrap_or_else(|| style.clone());
        let step = 1.5 * first.size;
        let (list_attrs, bullet) = match p.list {
            Some(list) => (
                format!(
                    " marL=\"{}\" indent=\"{}\" lvl=\"{}\"",
                    emu(f32::from(list.level + 1) * step),
                    -emu(step),
                    list.level
                ),
                if list.ordered {
                    format!(
                        "<a:buFont typeface=\"{0}\"/><a:buAutoNum type=\"arabicPeriod\" startAt=\"{1}\"/>",
                        xml(&first.family),
                        list.number
                    )
                } else {
                    format!(
                        "<a:buFont typeface=\"{}\"/><a:buChar char=\"{}\"/>",
                        xml(&first.family),
                        if list.level % 2 == 0 { "•" } else { "–" }
                    )
                },
            ),
            None => (" marL=\"0\" indent=\"0\"".into(), "<a:buNone/>".into()),
        };
        out.push_str(&format!(
            "<a:p><a:pPr{list_attrs} algn=\"{algn}\"><a:lnSpc><a:spcPts val=\"{}\"/></a:lnSpc><a:spcBef><a:spcPts val=\"{}\"/></a:spcBef><a:spcAft><a:spcPts val=\"0\"/></a:spcAft>{bullet}</a:pPr>{runs}<a:endParaRPr lang=\"zh-CN\" sz=\"{}\"/></a:p>",
            (style.line_height * 75.0).round() as u32,
            (before * 75.0).round() as u32,
            (first.size * 75.0).round() as u32
        ));
    }
    Ok(out)
}
fn run_props(s: &TextStyle, css: &Css, link: Option<&str>) -> Result<String> {
    let mut attrs = format!(
        " lang=\"zh-CN\" sz=\"{}\" b=\"{}\" i=\"{}\"",
        (s.size * 75.0).round() as u32,
        u8::from(s.weight >= 700),
        u8::from(s.italic)
    );
    if s.underline {
        attrs.push_str(" u=\"sng\"");
    }
    if s.strike {
        attrs.push_str(" strike=\"sngStrike\"");
    }
    if s.letter_spacing != 0.0 {
        attrs.push_str(&format!(
            " spc=\"{}\"",
            (s.letter_spacing * 75.0).round() as i32
        ));
    }
    match css.get("vertical-align").map(String::as_str) {
        Some("super") => attrs.push_str(" baseline=\"30000\""),
        Some("sub") => attrs.push_str(" baseline=\"-25000\""),
        _ => {}
    }
    let highlight = css
        .get("background")
        .map(|v| Color::parse(v))
        .transpose()?
        .map(|c| {
            format!(
                "<a:highlight><a:srgbClr val=\"{}\"/></a:highlight>",
                c.hex()
            )
        })
        .unwrap_or_default();
    // `font-family: Latin, CJK`: Office takes East Asian text from the second family.
    let latin = xml(&s.family);
    let ea = xml(s.fallback.first().unwrap_or(&s.family));
    Ok(format!(
        "<a:rPr{attrs}>{}{highlight}<a:latin typeface=\"{latin}\"/><a:ea typeface=\"{ea}\"/><a:cs typeface=\"{latin}\"/>{}</a:rPr>",
        match &s.gradient {
            Some(g) => gradient_fill(g, 1.0),
            None => fill(s.color, 1.0),
        },
        link.map(|id| format!("<a:hlinkClick r:id=\"{id}\"/>"))
            .unwrap_or_default()
    ))
}
/// A native table: spans as gridSpan/rowSpan with hMerge/vMerge on covered cells.
fn table(
    item: &Item,
    id: u32,
    (cells, columns, rows): (&[CellBox], &[f32], &[f32]),
    rels: &mut Vec<(String, String, String)>,
) -> Result<String> {
    let grid = columns
        .iter()
        .map(|w| format!("<a:gridCol w=\"{}\"/>", emu(*w)))
        .collect::<String>();
    let line = |tag: &str, b: &CellBorder| {
        if b.width <= 0.0 || b.color.3 == 0 {
            return format!("<a:{tag} w=\"0\"><a:noFill/></a:{tag}>");
        }
        let dash = match b.dash {
            Dash::Solid => "solid",
            Dash::Dashed => "dash",
            Dash::Dotted => "sysDot",
        };
        format!(
            "<a:{tag} w=\"{}\">{}<a:prstDash val=\"{dash}\"/></a:{tag}>",
            emu(b.width),
            fill(b.color, 1.0)
        )
    };
    let mut body = String::new();
    for (r, height) in rows.iter().enumerate() {
        body.push_str(&format!("<a:tr h=\"{}\">", emu(*height)));
        for c in 0..columns.len() {
            let owner = cells
                .iter()
                .find(|b| {
                    (b.row..b.row + b.rowspan).contains(&r)
                        && (b.col..b.col + b.colspan).contains(&c)
                })
                .ok_or_else(|| invalid("table grid has an uncovered cell"))?;
            let mut attrs = String::new();
            if r == owner.row && c == owner.col {
                if owner.colspan > 1 {
                    attrs.push_str(&format!(" gridSpan=\"{}\"", owner.colspan));
                }
                if owner.rowspan > 1 {
                    attrs.push_str(&format!(" rowSpan=\"{}\"", owner.rowspan));
                }
            } else {
                if c == owner.col && owner.colspan > 1 {
                    attrs.push_str(&format!(" gridSpan=\"{}\"", owner.colspan));
                }
                if c > owner.col {
                    attrs.push_str(" hMerge=\"1\"");
                }
                if r > owner.row {
                    attrs.push_str(" vMerge=\"1\"");
                }
            }
            let text = if r == owner.row && c == owner.col {
                paragraphs(&owner.paragraphs, &owner.text_style, 1.0, rels)?
            } else {
                String::new()
            };
            let [t, rr, b, l] = owner.padding;
            body.push_str(&format!(
                "<a:tc{attrs}><a:txBody><a:bodyPr/><a:lstStyle/>{}</a:txBody><a:tcPr marL=\"{}\" marR=\"{}\" marT=\"{}\" marB=\"{}\" anchor=\"{}\">{}{}{}{}{}</a:tcPr></a:tc>",
                if text.is_empty() { "<a:p/>".into() } else { text },
                emu(l),
                emu(rr),
                emu(t),
                emu(b),
                match owner.anchor {
                    VerticalAlign::Top => "t",
                    VerticalAlign::Middle => "ctr",
                    VerticalAlign::Bottom => "b",
                },
                line("lnL", &owner.borders[3]),
                line("lnR", &owner.borders[1]),
                line("lnT", &owner.borders[0]),
                line("lnB", &owner.borders[2]),
                fill(owner.fill, 1.0)
            ));
        }
        body.push_str("</a:tr>");
    }
    Ok(format!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{id}\" name=\"d:{}\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr><p:xfrm>{}</p:xfrm><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\"><a:tbl><a:tblPr/><a:tblGrid>{grid}</a:tblGrid>{body}</a:tbl></a:graphicData></a:graphic></p:graphicFrame>",
        xml(&item.id),
        off_ext(item.rect)
    ))
}
/// Custom geometry from page-unit sub-paths, each with its own fill and stroke flags.
fn custom_geometry(frame: Rect, paths: &[(&[Command], bool, bool)]) -> String {
    let pt = |x: f32, y: f32| {
        format!(
            "<a:pt x=\"{}\" y=\"{}\"/>",
            ((x - frame.x) * 1000.0).round() as i64,
            ((y - frame.y) * 1000.0).round() as i64
        )
    };
    let mut list = String::new();
    for (commands, fill, stroke) in paths {
        let mut path = String::new();
        for c in commands.iter() {
            path.push_str(&match *c {
                Command::M(x, y) => format!("<a:moveTo>{}</a:moveTo>", pt(x, y)),
                Command::L(x, y) => format!("<a:lnTo>{}</a:lnTo>", pt(x, y)),
                Command::C(a, b, c, d, e, f) => format!(
                    "<a:cubicBezTo>{}{}{}</a:cubicBezTo>",
                    pt(a, b),
                    pt(c, d),
                    pt(e, f)
                ),
                Command::Z => "<a:close/>".into(),
            });
        }
        list.push_str(&format!(
            "<a:path w=\"{}\" h=\"{}\" fill=\"{}\" stroke=\"{}\">{path}</a:path>",
            (frame.width * 1000.0).round().max(1.0) as i64,
            (frame.height * 1000.0).round().max(1.0) as i64,
            if *fill { "norm" } else { "none" },
            u8::from(*stroke)
        ));
    }
    format!(
        "<a:custGeom><a:avLst/><a:gdLst/><a:ahLst/><a:cxnLst/><a:rect l=\"0\" t=\"0\" r=\"r\" b=\"b\"/><a:pathLst>{list}</a:pathLst></a:custGeom>"
    )
}

/// PowerPoint's layout type and name for a page type.
pub(crate) fn layout_type(kind: Option<PageType>) -> (&'static str, &'static str) {
    match kind {
        None => ("blank", "Blank"),
        Some(PageType::Cover) => ("title", "Title Slide"),
        Some(PageType::Contents) => ("cust", "Contents"),
        Some(PageType::Section) => ("secHead", "Section Header"),
        Some(PageType::Content) => ("obj", "Title and Content"),
        Some(PageType::End) => ("cust", "End"),
    }
}
fn skeleton(pkg: &mut Package, family: &str, layouts: &[Option<PageType>]) {
    let family = xml(family);
    let tree = "<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree>";
    let ids = (0..layouts.len())
        .map(|i| {
            format!(
                "<p:sldLayoutId id=\"{}\" r:id=\"rLayout{}\"/>",
                2147483649 + i,
                i + 1
            )
        })
        .collect::<String>();
    pkg.text("ppt/slideMasters/slideMaster1.xml",format!("<p:sldMaster xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:cSld>{tree}</p:cSld><p:clrMap accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" bg1=\"lt1\" bg2=\"lt2\" folHlink=\"folHlink\" hlink=\"hlink\" tx1=\"dk1\" tx2=\"dk2\"/><p:sldLayoutIdLst>{ids}</p:sldLayoutIdLst><p:txStyles><p:titleStyle/><p:bodyStyle/><p:otherStyle/></p:txStyles></p:sldMaster>"),&format!("{PRES}slideMaster+xml"));
    let mut master_rels = vec![(
        "rTheme".into(),
        format!("{R}/theme"),
        "../theme/theme1.xml".into(),
    )];
    for (i, kind) in layouts.iter().enumerate() {
        let n = i + 1;
        master_rels.push((
            format!("rLayout{n}"),
            format!("{R}/slideLayout"),
            format!("../slideLayouts/slideLayout{n}.xml"),
        ));
        let (kind, name) = layout_type(*kind);
        pkg.text(&format!("ppt/slideLayouts/slideLayout{n}.xml"),format!("<p:sldLayout xmlns:p=\"{P}\" xmlns:a=\"{A}\" type=\"{kind}\" preserve=\"1\"><p:cSld name=\"{name}\">{tree}</p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>"),&format!("{PRES}slideLayout+xml"));
        pkg.relationships(
            &format!("ppt/slideLayouts/_rels/slideLayout{n}.xml.rels"),
            &[(
                "rMaster".into(),
                format!("{R}/slideMaster"),
                "../slideMasters/slideMaster1.xml".into(),
            )],
        );
    }
    pkg.relationships("ppt/slideMasters/_rels/slideMaster1.xml.rels", &master_rels);
    let mut colors = String::new();
    for (name, c) in [
        ("dk1", "111827"),
        ("lt1", "FFFFFF"),
        ("dk2", "334155"),
        ("lt2", "F1F5F9"),
        ("accent1", "1D4ED8"),
        ("accent2", "0D9488"),
        ("accent3", "D97706"),
        ("accent4", "64748B"),
        ("accent5", "4F46E5"),
        ("accent6", "BE123C"),
        ("hlink", "2563EB"),
        ("folHlink", "7C3AED"),
    ] {
        colors.push_str(&format!("<a:{name}><a:srgbClr val=\"{c}\"/></a:{name}>"));
    }
    let fill = "<a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>";
    let fills = fill.repeat(3);
    let lines = format!("<a:ln w=\"9525\">{fill}<a:prstDash val=\"solid\"/></a:ln>").repeat(3);
    let effects = "<a:effectStyle><a:effectLst/></a:effectStyle>".repeat(3);
    let theme = format!(
        "<a:theme xmlns:a=\"{A}\" name=\"Deck\"><a:themeElements><a:clrScheme name=\"Deck\">{colors}</a:clrScheme><a:fontScheme name=\"Deck\"><a:majorFont><a:latin typeface=\"{family}\"/><a:ea typeface=\"{family}\"/><a:cs typeface=\"\"/></a:majorFont><a:minorFont><a:latin typeface=\"{family}\"/><a:ea typeface=\"{family}\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme><a:fmtScheme name=\"Deck\"><a:fillStyleLst>{fills}</a:fillStyleLst><a:lnStyleLst>{lines}</a:lnStyleLst><a:effectStyleLst>{effects}</a:effectStyleLst><a:bgFillStyleLst>{fills}</a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"
    );
    pkg.text("ppt/theme/theme1.xml", theme, THEME);
}
const THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";
/// The notes master every notes page derives from: slide image above, notes text below.
fn notes_master(pkg: &mut Package) {
    // Its own copy of the deck theme, as Office expects.
    let theme = pkg.entries["ppt/theme/theme1.xml"].clone();
    pkg.bytes("ppt/theme/theme2.xml", theme, THEME);
    pkg.text("ppt/notesMasters/notesMaster1.xml", format!("<p:notesMaster xmlns:p=\"{P}\" xmlns:a=\"{A}\" xmlns:r=\"{R}\"><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/><p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Slide Image\"/><p:cNvSpPr><a:spLocks noGrp=\"1\" noRot=\"1\" noChangeAspect=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"sldImg\" idx=\"2\"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"381000\" y=\"685800\"/><a:ext cx=\"6096000\" cy=\"3429000\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:sp><p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"Notes\"/><p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr><p:nvPr><p:ph type=\"body\" sz=\"quarter\" idx=\"1\"/></p:nvPr></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"685800\" y=\"4343400\"/><a:ext cx=\"5486400\" cy=\"4114800\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:endParaRPr lang=\"zh-CN\"/></a:p></p:txBody></p:sp></p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:notesStyle><a:lvl1pPr><a:defRPr sz=\"1200\"/></a:lvl1pPr></p:notesStyle></p:notesMaster>"), &format!("{PRES}notesMaster+xml"));
    pkg.relationships(
        "ppt/notesMasters/_rels/notesMaster1.xml.rels",
        &[(
            "rTheme".into(),
            format!("{R}/theme"),
            "../theme/theme2.xml".into(),
        )],
    );
}
