use lopdf::{Document, Object, Stream, dictionary};
use pdf_core::{inspect_pdf, split_pdf_by_bookmarks};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static SEQ: AtomicU64 = AtomicU64::new(1);

fn temp_path(name: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    std::env::temp_dir().join(format!("siber_paper_bmsplit_{pid}_{n}_{name}"))
}

fn encode_title(s: &str) -> Object {
    if s.is_ascii() {
        lopdf::text_string(s)
    } else {
        let mut bytes = Vec::with_capacity(2 + s.len() * 2);
        bytes.extend_from_slice(&[0xFE, 0xFF]);
        for u in s.encode_utf16() {
            bytes.extend_from_slice(&u.to_be_bytes());
        }
        Object::String(bytes, lopdf::StringFormat::Hexadecimal)
    }
}

fn create_outlined_pdf(path: &std::path::Path, include_outlines: bool) {
    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();
    let mut page_ids = Vec::new();
    for _ in 0..6 {
        let content_id = doc.add_object(Stream::new(dictionary! {}, Vec::new()));
        let pid = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Contents" => content_id,
        });
        kids.push(Object::Reference(pid));
        page_ids.push(pid);
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Count" => 6i64,
            "Kids" => kids,
        }),
    );

    let mut catalog = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    };

    if include_outlines {
        let outlines_id = doc.new_object_id();
        let ch1_id = doc.new_object_id();
        let sec1_1_id = doc.new_object_id();
        let ch2_id = doc.new_object_id();
        let dup_ch2_id = doc.new_object_id();

        // Ch 1 starts on page 2 (so page 1 is Front Matter), has child Sec 1.1 on page 3.
        // Ch 2 starts on page 4, duplicate bookmark also targets page 4 (must be deduped).
        doc.objects.insert(
            sec1_1_id,
            Object::Dictionary(dictionary! {
                "Title" => encode_title("CON"),
                "Parent" => ch1_id,
                "Dest" => vec![Object::Reference(page_ids[2]), Object::Name(b"Fit".to_vec())],
            }),
        );
        doc.objects.insert(
            ch1_id,
            Object::Dictionary(dictionary! {
                "Title" => encode_title("Chapter 1: Intro / Scope?"),
                "Parent" => outlines_id,
                "First" => sec1_1_id,
                "Last" => sec1_1_id,
                "Next" => ch2_id,
                "Dest" => vec![Object::Reference(page_ids[1]), Object::Name(b"Fit".to_vec())],
            }),
        );
        doc.objects.insert(
            ch2_id,
            Object::Dictionary(dictionary! {
                "Title" => encode_title("فصل دوم"),
                "Parent" => outlines_id,
                "Prev" => ch1_id,
                "Next" => dup_ch2_id,
                "Dest" => vec![Object::Reference(page_ids[3]), Object::Name(b"Fit".to_vec())],
            }),
        );
        doc.objects.insert(
            dup_ch2_id,
            Object::Dictionary(dictionary! {
                "Title" => encode_title("Duplicate Page 4"),
                "Parent" => outlines_id,
                "Prev" => ch2_id,
                "Dest" => vec![Object::Reference(page_ids[3]), Object::Name(b"Fit".to_vec())],
            }),
        );
        doc.objects.insert(
            outlines_id,
            Object::Dictionary(dictionary! {
                "Type" => "Outlines",
                "First" => ch1_id,
                "Last" => dup_ch2_id,
                "Count" => 4i64,
            }),
        );
        catalog.set("Outlines", outlines_id);
    }

    let catalog_id = doc.add_object(catalog);
    doc.trailer.set("Root", catalog_id);
    doc.save(path).expect("save outlined pdf");
}

#[test]
fn split_by_bookmarks_respects_depth_front_matter_dedup_and_safe_names() {
    let src = temp_path("book.pdf");
    let out_top = temp_path("out_top");
    let out_sub = temp_path("out_sub");
    create_outlined_pdf(&src, true);

    // Depth 0: Front Matter (p.1), Chapter 1 (p.2-3), فصل دوم (p.4-6); dup on p.4 collapsed.
    let top_parts = split_pdf_by_bookmarks(&src, 0, &out_top).expect("split depth 0");
    assert_eq!(top_parts.len(), 3, "got: {top_parts:?}");
    assert_eq!((top_parts[0].start_page, top_parts[0].end_page), (1, 1));
    assert_eq!((top_parts[1].start_page, top_parts[1].end_page), (2, 3));
    assert_eq!((top_parts[2].start_page, top_parts[2].end_page), (4, 6));

    let name1 = top_parts[1].path.file_name().unwrap().to_string_lossy();
    assert_eq!(name1, "01_Chapter_1_Intro_Scope.pdf");
    let name2 = top_parts[2].path.file_name().unwrap().to_string_lossy();
    assert_eq!(name2, "02_فصل_دوم.pdf");

    for part in &top_parts {
        let expected_pages = part.end_page - part.start_page + 1;
        let meta = inspect_pdf(&part.path).expect("inspect split part");
        assert_eq!(meta.page_count, expected_pages);
    }

    // Depth 1: Front Matter (p.1), Chapter 1 (p.2), CON_section (p.3), فصل دوم (p.4-6).
    let sub_parts = split_pdf_by_bookmarks(&src, 1, &out_sub).expect("split depth 1");
    assert_eq!(sub_parts.len(), 4, "got: {sub_parts:?}");
    let con_name = sub_parts[2].path.file_name().unwrap().to_string_lossy();
    assert_eq!(con_name, "02_CON_section.pdf");
    assert_eq!((sub_parts[1].start_page, sub_parts[1].end_page), (2, 2));
    assert_eq!((sub_parts[2].start_page, sub_parts[2].end_page), (3, 3));

    let _ = std::fs::remove_dir_all(&out_top);
    let _ = std::fs::remove_dir_all(&out_sub);
    let _ = std::fs::remove_file(&src);
}

#[test]
fn split_by_bookmarks_errors_clearly_when_pdf_has_no_bookmarks() {
    let src = temp_path("plain.pdf");
    let out_dir = temp_path("out_plain");
    create_outlined_pdf(&src, false);

    let err = split_pdf_by_bookmarks(&src, 0, &out_dir).expect_err("expected no-bookmarks error");
    assert!(
        err.to_string().contains("no bookmarks"),
        "unexpected error: {err}"
    );
    let _ = std::fs::remove_file(&src);
}
