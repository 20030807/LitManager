use std::fs;
use std::path::{Path, PathBuf};

pub fn resolve_data_dir() -> PathBuf {
    let base = if let Ok(custom) = std::env::var("LITMANAGER_DATA_DIR") {
        let p = PathBuf::from(custom);
        if !p.as_os_str().is_empty() {
            p
        } else {
            default_data_root()
        }
    } else {
        default_data_root()
    };

    let storage = base.join("storage");
    let _ = fs::create_dir_all(&storage);
    base
}

fn installed_data_root() -> PathBuf {
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local_app_data);
        if !p.as_os_str().is_empty() {
            return p.join("LitManager").join("data");
        }
    }
    if let Ok(app_data) = std::env::var("APPDATA") {
        let p = PathBuf::from(app_data);
        if !p.as_os_str().is_empty() {
            return p.join("LitManager").join("data");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("data")
}

fn is_dir_writable(data_root: &Path) -> bool {
    let storage = data_root.join("storage");
    if fs::create_dir_all(&storage).is_err() {
        return false;
    }
    let probe = data_root.join(".write_test");
    if fs::write(&probe, b"ok").is_err() {
        return false;
    }
    let _ = fs::remove_file(&probe);
    true
}

fn default_data_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let s = dir.to_string_lossy().to_lowercase();
            // In dev/target builds, store data in project root instead of target/release
            if s.ends_with("target\\debug")
                || s.ends_with("target\\release")
                || s.ends_with("target/debug")
                || s.ends_with("target/release")
            {
                if let Some(root) = dir.ancestors().nth(3) {
                    return root.join("data");
                }
            }
            // Installed mode: marker file written by Setup installer or Program Files directory
            if dir.join(".installed").exists()
                || s.contains("\\program files\\")
                || s.contains("\\program files (x86)\\")
                || s.contains("/program files/")
                || s.contains("/program files (x86)/")
            {
                return installed_data_root();
            }
            // Portable mode if sibling data/ is writable, otherwise fall back to %LOCALAPPDATA%
            let portable = dir.join("data");
            if is_dir_writable(&portable) {
                return portable;
            }
            return installed_data_root();
        }
    }
    installed_data_root()
}

pub fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file");

    let mut out = String::with_capacity(base.len());
    for ch in base.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control() {
            out.push('_');
        } else {
            out.push(ch);
        }
    }

    let trimmed = out.trim().trim_matches('.');
    if trimmed.is_empty() {
        "file".to_string()
    } else {
        let chars: Vec<char> = trimmed.chars().collect();
        if chars.len() > 140 {
            // Preserve extension
            if let Some(dot) = trimmed.rfind('.') {
                let ext = &trimmed[dot..];
                let stem_max = 130usize.saturating_sub(ext.chars().count());
                let stem: String = trimmed[..dot].chars().take(stem_max).collect();
                format!("{}{}", stem.trim_end(), ext)
            } else {
                chars.into_iter().take(140).collect()
            }
        } else {
            trimmed.to_string()
        }
    }
}

pub fn unique_dest_path(dir: &Path, filename: &str) -> PathBuf {
    let clean = sanitize_filename(filename);
    let candidate = dir.join(&clean);
    if !candidate.exists() {
        return candidate;
    }

    let p = Path::new(&clean);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");

    for i in 1..10000 {
        let next_name = if ext.is_empty() {
            format!("{} ({})", stem, i)
        } else {
            format!("{} ({}).{}", stem, i, ext)
        };
        let next = dir.join(next_name);
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{}_{}", uuid::Uuid::new_v4(), clean))
}

pub fn ensure_paper_dir(data_dir: &Path, paper_id: &str) -> std::io::Result<PathBuf> {
    let dir = data_dir.join("storage").join(paper_id);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn copy_managed_paper(
    data_dir: &Path,
    paper_id: &str,
    src_path: &Path,
) -> std::io::Result<(String, String, u64)> {
    let orig_name = src_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("paper.pdf");
    let dir = ensure_paper_dir(data_dir, paper_id)?;
    let dest = unique_dest_path(&dir, orig_name);
    fs::copy(src_path, &dest)?;
    let size = fs::metadata(&dest)?.len();
    let stored_name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(orig_name)
        .to_string();
    let rel = format!("storage/{}/{}", paper_id, stored_name);
    Ok((rel, stored_name, size))
}

pub fn save_managed_paper_bytes(
    data_dir: &Path,
    paper_id: &str,
    filename: &str,
    bytes: &[u8],
) -> std::io::Result<(String, String, u64, PathBuf)> {
    let dir = ensure_paper_dir(data_dir, paper_id)?;
    let dest = unique_dest_path(&dir, filename);
    fs::write(&dest, bytes)?;
    let size = bytes.len() as u64;
    let stored_name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("paper.pdf")
        .to_string();
    let rel = format!("storage/{}/{}", paper_id, stored_name);
    Ok((rel, stored_name, size, dest))
}

pub fn copy_managed_attachment(
    data_dir: &Path,
    paper_id: &str,
    src_path: &Path,
) -> std::io::Result<(String, String, u64)> {
    let orig_name = src_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("attachment");
    let dir = ensure_paper_dir(data_dir, paper_id)?.join("attachments");
    fs::create_dir_all(&dir)?;
    let dest = unique_dest_path(&dir, orig_name);
    fs::copy(src_path, &dest)?;
    let size = fs::metadata(&dest)?.len();
    let stored_name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(orig_name)
        .to_string();
    let rel = format!("storage/{}/attachments/{}", paper_id, stored_name);
    Ok((rel, orig_name.to_string(), size))
}

pub fn save_managed_attachment_bytes(
    data_dir: &Path,
    paper_id: &str,
    filename: &str,
    bytes: &[u8],
) -> std::io::Result<(String, String, u64)> {
    let dir = ensure_paper_dir(data_dir, paper_id)?.join("attachments");
    fs::create_dir_all(&dir)?;
    let dest = unique_dest_path(&dir, filename);
    fs::write(&dest, bytes)?;
    let size = bytes.len() as u64;
    let stored_name = dest
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(filename)
        .to_string();
    let rel = format!("storage/{}/attachments/{}", paper_id, stored_name);
    Ok((rel, filename.to_string(), size))
}

pub fn resolve_abs_path(data_dir: &Path, stored_path: &str, storage_mode: &str) -> PathBuf {
    if storage_mode == "managed" {
        let normalized = stored_path.replace('/', std::path::MAIN_SEPARATOR_STR);
        let p = PathBuf::from(&normalized);
        if p.is_absolute() {
            p
        } else {
            data_dir.join(p)
        }
    } else {
        PathBuf::from(stored_path)
    }
}

pub fn remove_paper_dir(data_dir: &Path, paper_id: &str) {
    let dir = data_dir.join("storage").join(paper_id);
    if dir.exists() {
        let _ = fs::remove_dir_all(dir);
    }
}

pub fn remove_managed_file(data_dir: &Path, stored_path: &str, storage_mode: &str) {
    if storage_mode != "managed" {
        return;
    }
    let abs = resolve_abs_path(data_dir, stored_path, storage_mode);
    // Safety check: only delete inside data_dir/storage
    let storage_root = data_dir.join("storage");
    if abs.starts_with(&storage_root) && abs.exists() {
        let _ = fs::remove_file(abs);
    }
}

pub fn guess_attachment_kind(filename: &str) -> &'static str {
    let lower = filename.to_lowercase();
    if lower.contains("翻译")
        || lower.contains("译文")
        || lower.contains("中译")
        || lower.contains("中文")
        || lower.contains("_zh")
        || lower.contains("-zh")
        || lower.contains(" zh")
        || lower.contains("_cn")
        || lower.contains("-cn")
        || lower.contains("translat")
        || lower.contains("chinese")
        || lower.contains("译")
    {
        return "translation";
    }

    let ext = Path::new(&lower)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    match ext {
        "ppt" | "pptx" | "key" | "odp" => "slides",
        "md" | "txt" | "doc" | "docx" | "rtf" | "xmind" => "notes",
        "zip" | "rar" | "7z" | "tar" | "gz" | "py" | "ipynb" | "m" | "rs" | "js" | "ts" | "cpp"
        | "c" | "h" | "mat" | "csv" | "xlsx" | "xls" => "code",
        _ => "other",
    }
}

pub fn clean_filename_to_title_and_year(filename: &str) -> (String, Option<i32>) {
    let stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename);

    let normalized = stem
        .replace('_', " ")
        .replace("  ", " ")
        .trim()
        .to_string();

    // Detect 4-digit year between 1980 and 2035
    let mut detected_year: Option<i32> = None;
    let bytes = normalized.as_bytes();
    if bytes.len() >= 4 {
        for i in 0..=(bytes.len() - 4) {
            if bytes[i..i + 4].iter().all(|b| b.is_ascii_digit()) {
                let left_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
                let right_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_digit();
                if left_ok && right_ok {
                    if let Ok(s) = std::str::from_utf8(&bytes[i..i + 4]) {
                        if let Ok(y) = s.parse::<i32>() {
                            if (1980..=2035).contains(&y) {
                                detected_year = Some(y);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    let title = if normalized.is_empty() {
        stem.to_string()
    } else {
        normalized
    };
    (title, detected_year)
}
