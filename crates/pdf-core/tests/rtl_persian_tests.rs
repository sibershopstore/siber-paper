use lopdf::{Document, Object, Stream, dictionary};
use pdf_core::{
    AddTextOptions, HeaderFooterConfig, NormalizedRect, PdfError, RgbColor, TextEditStyle,
    add_header_footer_bates, add_stamp, add_text_annotation_rich, add_watermark, create_sample_pdf,
    docx_to_pdf, edit_text_block_styled, export_to_docx, export_to_html, export_to_markdown,
    extract_text, fill_form_fields, find_and_replace_text, inspect_page_elements, inspect_pdf,
    render_page_png, search_text, update_metadata,
};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_path(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("siber_paper_rtl_{pid}_{n}_{name}"))
}

fn is_missing_font_err(err: &PdfError) -> bool {
    matches!(err, PdfError::InvalidInput(msg) if msg.contains("No installed embeddable TrueType font"))
}

fn create_form_pdf(path: &std::path::Path) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let page_id = doc.new_object_id();
    let field_id = doc.add_object(dictionary! {
        "Type" => "Annot",
        "Subtype" => "Widget",
        "FT" => "Tx",
        "T" => lopdf::text_string("full_name"),
        "Rect" => vec![50.into(), 700.into(), 320.into(), 732.into()],
        "P" => page_id,
    });
    let acro_id = doc.add_object(dictionary! {
        "Fields" => vec![Object::Reference(field_id)],
    });
    let content_id = doc.add_object(Stream::new(dictionary! {}, Vec::new()));
    doc.objects.insert(
        page_id,
        Object::Dictionary(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Contents" => content_id,
            "Annots" => vec![Object::Reference(field_id)],
        }),
    );
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => 1i64,
            "Kids" => vec![Object::Reference(page_id)],
        }),
    );
    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
        "AcroForm" => acro_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.save(path).expect("save form pdf");
}

fn create_persian_docx(path: &std::path::Path, text: &str) {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:bidi/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>
  </w:body>
</w:document>"#
    );
    let file = std::fs::File::create(path).expect("create docx");
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    zip.start_file("word/document.xml", opts)
        .expect("start document.xml");
    zip.write_all(xml.as_bytes()).expect("write document.xml");
    zip.finish().expect("finish docx");
}

#[test]
fn persian_add_text_copy_search_replace_and_exports_roundtrip() {
    let src = temp_path("src.pdf");
    let with_text = temp_path("with_persian.pdf");
    let replaced = temp_path("replaced_persian.pdf");
    let out_md = temp_path("out.md");
    let out_html = temp_path("out.html");
    let out_docx = temp_path("out.docx");
    create_sample_pdf(&src, 1).expect("sample pdf");

    let persian = "گزارش چاپ کتاب\u{200c}ها فارسی پژواک ۱۴۰۵ PDF";
    let res = add_text_annotation_rich(
        &src,
        1,
        persian,
        0.90,
        0.25,
        14.0,
        "sans",
        false,
        false,
        false,
        false,
        RgbColor::default(),
        &AddTextOptions::default(),
        &with_text,
    );
    if let Err(ref e) = res
        && is_missing_font_err(e)
    {
        return;
    }
    res.expect("add Persian text annotation");

    // 1. Copy/select layer (inspect_page_elements)
    let inspected = inspect_page_elements(&with_text, 1).expect("inspect page");
    let joined_blocks = inspected
        .text_blocks
        .iter()
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        joined_blocks.contains("گزارش")
            && joined_blocks.contains("پژواک")
            && joined_blocks.contains("فارسی")
            && joined_blocks.contains("چاپ"),
        "expected logical Persian in inspect_page_elements, got: {joined_blocks:?}"
    );
    assert!(
        joined_blocks.contains("کتاب\u{200c}ها"),
        "expected ZWNJ preserved in inspect_page_elements, got: {joined_blocks:?}"
    );

    // 2. Plain text extraction
    let extracted = extract_text(&with_text, None).expect("extract text");
    assert!(
        extracted.contains("گزارش") && extracted.contains("پژواک") && extracted.contains("۱۴۰۵"),
        "expected logical Persian in extract_text, got: {extracted:?}"
    );
    assert!(
        extracted.contains("کتاب\u{200c}ها"),
        "expected ZWNJ preserved in extract_text, got: {extracted:?}"
    );

    // 3. Cross-script search (Persian vs Arabic Yeh/Kaf, Persian vs ASCII digits)
    assert!(
        !search_text(&with_text, "کتاب")
            .expect("search کتاب")
            .is_empty(),
        "expected hit for کتاب"
    );
    assert!(
        !search_text(&with_text, "كتاب")
            .expect("search Arabic كتاب")
            .is_empty(),
        "expected hit for Arabic كتاب"
    );
    assert!(
        !search_text(&with_text, "فارسي")
            .expect("search Arabic فارسي")
            .is_empty(),
        "expected hit for Arabic فارسي"
    );
    assert!(
        !search_text(&with_text, "1405")
            .expect("search ASCII 1405")
            .is_empty(),
        "expected hit for ASCII 1405"
    );

    // 4. Normalized find and replace
    let hits = find_and_replace_text(&with_text, "فارسي", "ایرانی", Some(1), &replaced)
        .expect("replace normalized Persian word");
    assert!(hits >= 1);
    let rep_text = extract_text(&replaced, None).expect("extract replaced");
    assert!(
        rep_text.contains("ایرانی"),
        "expected replacement ایرانی in {rep_text:?}"
    );

    // 5. Markdown export
    export_to_markdown(&with_text, &out_md).expect("export md");
    let md = std::fs::read_to_string(&out_md).expect("read md");
    assert!(md.contains("گزارش") && md.contains("پژواک"));

    // 6. HTML export
    export_to_html(&with_text, &out_html).expect("export html");
    let html = std::fs::read_to_string(&out_html).expect("read html");
    assert!(
        html.contains(r#"dir="rtl""#),
        "expected dir=\"rtl\" in HTML"
    );
    assert!(html.contains("گزارش") && html.contains("پژواک"));

    // 7. DOCX export
    export_to_docx(&with_text, &out_docx).expect("export docx");
    let docx_file = std::fs::File::open(&out_docx).expect("open docx");
    let mut zip = ZipArchive::new(docx_file).expect("read docx zip");
    let mut xml = String::new();
    zip.by_name("word/document.xml")
        .expect("document.xml")
        .read_to_string(&mut xml)
        .expect("read document.xml");
    assert!(xml.contains("<w:bidi/>"), "expected <w:bidi/> in docx");
    assert!(xml.contains("<w:rtl/>"), "expected <w:rtl/> in docx");
    assert!(xml.contains("گزارش") && xml.contains("پژواک"));
}

#[test]
fn persian_in_place_edit_shapes_rtl_instead_of_reusing_the_original_font() {
    let src = temp_path("edit_src.pdf");
    let seeded = temp_path("edit_seeded.pdf");
    let edited = temp_path("edit_edited.pdf");
    create_sample_pdf(&src, 1).expect("sample pdf");

    let phrase = "چطوری ۱۴۰۵";
    let res = add_text_annotation_rich(
        &src,
        1,
        phrase,
        0.95,
        0.25,
        32.0,
        "sans",
        true,
        false,
        false,
        false,
        RgbColor::default(),
        &AddTextOptions::default(),
        &seeded,
    );
    if let Err(ref e) = res
        && is_missing_font_err(e)
    {
        return;
    }
    res.expect("seed Persian text");

    let blocks = inspect_page_elements(&seeded, 1)
        .expect("inspect seeded page")
        .text_blocks;
    let block = blocks
        .iter()
        .find(|b| b.text.contains("چطوری"))
        .expect("Persian text block");
    edit_text_block_styled(
        &seeded,
        1,
        block.op_index,
        phrase,
        &TextEditStyle::default(),
        &edited,
    )
    .expect("edit Persian block with original font selected");

    let before = render_page_png(&seeded, 1, 2.0).expect("render seeded PDF");
    let after = render_page_png(&edited, 1, 2.0).expect("render edited PDF");
    let before_img =
        image::load_from_memory_with_format(&before.png_bytes, image::ImageFormat::Png)
            .expect("decode seeded render")
            .to_rgba8();
    let after_img = image::load_from_memory_with_format(&after.png_bytes, image::ImageFormat::Png)
        .expect("decode edited render")
        .to_rgba8();
    assert_eq!(before_img.dimensions(), after_img.dimensions());
    let changed_pixels = before_img
        .pixels()
        .zip(after_img.pixels())
        .filter(|(a, b)| a.0.iter().zip(b.0.iter()).any(|(x, y)| x.abs_diff(*y) > 32))
        .count();
    assert!(
        changed_pixels <= 1000,
        "editing a Persian block with the same text must keep the RTL glyph order and layout \
         ({changed_pixels} pixels changed)"
    );

    let extracted = extract_text(&edited, None).expect("extract edited text");
    assert!(
        extracted.contains("چطوری") && extracted.contains("۱۴۰۵"),
        "expected logical Persian after in-place edit, got: {extracted:?}"
    );
}

#[test]
fn persian_watermark_stamp_header_footer_metadata_forms_and_docx_to_pdf() {
    let src = temp_path("ops_src.pdf");
    let wm_out = temp_path("ops_wm.pdf");
    let stamp_out = temp_path("ops_stamp.pdf");
    let hf_out = temp_path("ops_hf.pdf");
    let meta_out = temp_path("ops_meta.pdf");
    create_sample_pdf(&src, 1).expect("sample pdf");

    let wm_res = add_watermark(&src, "محرمانه ۱۴۰۵", 0.25, 48.0, &wm_out);
    if let Err(ref e) = wm_res
        && is_missing_font_err(e)
    {
        return;
    }
    wm_res.expect("persian watermark");
    let wm_doc = Document::load(&wm_out).expect("load watermark pdf");
    let wm_text = wm_doc.extract_text(&[1]).expect("extract watermark");
    assert!(
        wm_text.contains("محرمانه") && wm_text.contains("۱۴۰۵"),
        "watermark text missing: {wm_text:?}"
    );

    add_stamp(
        &src,
        1,
        "تایید شده",
        NormalizedRect {
            x: 0.2,
            y: 0.2,
            width: 0.4,
            height: 0.14,
        },
        RgbColor {
            r: 0.1,
            g: 0.5,
            b: 0.2,
        },
        &stamp_out,
    )
    .expect("persian stamp");
    let stamp_doc = Document::load(&stamp_out).expect("load stamp pdf");
    let stamp_text = stamp_doc.extract_text(&[1]).expect("extract stamp");
    assert!(
        stamp_text.contains("تایید") && stamp_text.contains("شده"),
        "stamp text missing: {stamp_text:?}"
    );

    add_header_footer_bates(
        &src,
        &HeaderFooterConfig {
            header_text: Some("شرکت نمونه تهران".into()),
            footer_text: Some("محرمانه".into()),
            include_page_numbers: true,
            bates_prefix: None,
            bates_start: 1,
            font_size: 10.0,
        },
        &hf_out,
    )
    .expect("persian header footer");
    let hf_text = extract_text(&hf_out, None).expect("extract header footer");
    assert!(
        hf_text.contains("تهران") && hf_text.contains("محرمانه"),
        "header/footer text missing: {hf_text:?}"
    );

    update_metadata(
        &src,
        Some("گزارش سالانه ۱۴۰۵"),
        Some("امیر رضایی"),
        Some("فارسی"),
        Some("کتاب, گزارش"),
        &meta_out,
    )
    .expect("persian metadata");
    let meta = inspect_pdf(&meta_out).expect("inspect metadata");
    assert_eq!(meta.title.as_deref(), Some("گزارش سالانه ۱۴۰۵"));
    assert_eq!(meta.author.as_deref(), Some("امیر رضایی"));
    assert_eq!(meta.subject.as_deref(), Some("فارسی"));

    // Form filling with Persian text (UTF-16BE /V + Type0 /AP)
    let form_src = temp_path("form_src.pdf");
    let form_out = temp_path("form_out.pdf");
    create_form_pdf(&form_src);
    let mut vals = HashMap::new();
    vals.insert("full_name".to_string(), "پریسا کریمی".to_string());
    let updated = fill_form_fields(&form_src, &vals, &form_out).expect("fill Persian form");
    assert_eq!(updated, 1);
    let fields = pdf_core::list_form_fields(&form_out).expect("list form fields");
    assert_eq!(fields[0].value, "پریسا کریمی");

    // DOCX -> PDF round-trip with Persian text
    let docx_in = temp_path("persian_in.docx");
    let pdf_out = temp_path("persian_from_docx.pdf");
    create_persian_docx(&docx_in, "این متن فارسی در فایل ورد می\u{200c}باشد");
    let pages = docx_to_pdf(&docx_in, &pdf_out).expect("persian docx to pdf");
    assert_eq!(pages, 1);
    let roundtrip = extract_text(&pdf_out, None).expect("extract from docx pdf");
    assert!(
        roundtrip.contains("فارسی") && roundtrip.contains("می\u{200c}باشد"),
        "docx_to_pdf Persian text missing: {roundtrip:?}"
    );
}
