use lopdf::{Document, Object};
use std::path::Path;

#[derive(Debug, Default, Clone)]
pub struct PdfMeta {
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub page_count: Option<i32>,
}

pub fn extract_pdf_metadata(path: &Path) -> PdfMeta {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext != "pdf" {
        return PdfMeta::default();
    }

    let Ok(doc) = Document::load(path) else {
        return PdfMeta::default();
    };

    let page_count = doc.get_pages().len();
    let mut meta = PdfMeta {
        page_count: if page_count > 0 {
            Some(page_count as i32)
        } else {
            None
        },
        ..Default::default()
    };

    if let Ok(info_obj) = doc.trailer.get(b"Info") {
        let info_dict = match info_obj {
            Object::Reference(id) => doc.get_dictionary(*id).ok(),
            Object::Dictionary(d) => Some(d),
            _ => None,
        };

        if let Some(dict) = info_dict {
            if let Ok(obj) = dict.get(b"Title") {
                let s = decode_pdf_object_string(&doc, obj);
                if is_meaningful_title(&s) {
                    meta.title = Some(s);
                }
            }
            if let Ok(obj) = dict.get(b"Author") {
                let s = decode_pdf_object_string(&doc, obj);
                if !s.is_empty() && s.len() <= 240 {
                    meta.author = Some(s);
                }
            }
            if let Ok(obj) = dict.get(b"CreationDate") {
                let s = decode_pdf_object_string(&doc, obj);
                meta.year = extract_year_from_pdf_date(&s);
            }
        }
    }

    meta
}

fn decode_pdf_object_string(doc: &Document, obj: &Object) -> String {
    let resolved = match obj {
        Object::Reference(id) => doc.get_object(*id).ok(),
        other => Some(other),
    };
    let Some(Object::String(bytes, _)) = resolved else {
        return String::new();
    };

    let decoded = if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        // UTF-16BE
        let utf16: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&utf16)
    } else if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        // UTF-16LE
        let utf16: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&utf16)
    } else if let Ok(utf8) = std::str::from_utf8(bytes) {
        utf8.to_string()
    } else {
        bytes.iter().map(|&b| b as char).collect()
    };

    decoded
        .replace('\0', "")
        .replace('\r', " ")
        .replace('\n', " ")
        .trim()
        .to_string()
}

fn is_meaningful_title(title: &str) -> bool {
    if title.len() < 3 || title.len() > 260 {
        return false;
    }
    let lower = title.to_lowercase();
    let junk = [
        "untitled",
        "microsoft word",
        "document",
        "latex",
        "powerpoint",
        "presentation",
        "adobe",
        "print",
        "paper",
        "manuscript",
    ];
    if junk.iter().any(|j| lower == *j) || lower.starts_with("microsoft word -") {
        return false;
    }
    if lower.ends_with(".pdf") || lower.ends_with(".docx") || lower.ends_with(".dvi") {
        return false;
    }
    true
}

fn extract_year_from_pdf_date(s: &str) -> Option<i32> {
    let cleaned = s.trim_start_matches("D:").trim();
    if cleaned.len() >= 4 && cleaned.as_bytes()[..4].iter().all(|b| b.is_ascii_digit()) {
        if let Ok(y) = cleaned[..4].parse::<i32>() {
            if (1980..=2035).contains(&y) {
                return Some(y);
            }
        }
    }
    None
}
