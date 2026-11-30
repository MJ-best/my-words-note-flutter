use crate::error::{LexoraError, Result};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ExtractedPage {
    pub page_number: u32,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct ExtractedDocument {
    pub file_name: String,
    pub mime_type: String,
    pub file_hash: String,
    pub pages: Vec<ExtractedPage>,
}

/// Extracts page-tagged text locally offline from PDF, TXT, or Markdown files (FR-05-01, FR-05-02).
pub fn extract_file(path: &Path) -> Result<ExtractedDocument> {
    if !path.exists() {
        return Err(LexoraError::Ingestion(format!(
            "file does not exist: {}",
            path.display()
        )));
    }

    let bytes = std::fs::read(path)?;
    if bytes.is_empty() {
        return Err(LexoraError::Ingestion("file is empty".into()));
    }

    let file_hash = sha256_hex(&bytes);
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "document".to_string());

    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let is_pdf = ext == "pdf" || bytes.starts_with(b"%PDF");

    if is_pdf {
        let pages = extract_pdf_pages(&bytes)?;
        let non_empty_chars: usize = pages.iter().map(|p| p.text.trim().len()).sum();
        if non_empty_chars == 0 {
            return Err(LexoraError::Ingestion(
                "PDF contains no extractable text layer (scanned image PDF requires OCR)".into(),
            ));
        }
        Ok(ExtractedDocument {
            file_name,
            mime_type: "application/pdf".to_string(),
            file_hash,
            pages,
        })
    } else {
        let text = String::from_utf8_lossy(&bytes).to_string();
        if text.trim().is_empty() {
            return Err(LexoraError::Ingestion("text document is empty".into()));
        }
        let pages = split_text_into_sections(&text);
        let mime = if ext == "md" || ext == "markdown" {
            "text/markdown"
        } else {
            "text/plain"
        };
        Ok(ExtractedDocument {
            file_name,
            mime_type: mime.to_string(),
            file_hash,
            pages,
        })
    }
}

/// Extracts text from PDF bytes page-by-page using layout-aware `pdf-extract`
/// (preserving line breaks and glyph spacing across Td/Tm/TJ operators and Unicode CMaps),
/// with `lopdf` encryption detection and fallback page extraction.
fn extract_pdf_pages(bytes: &[u8]) -> Result<Vec<ExtractedPage>> {
    // Fast pre-check for encrypted PDFs via lopdf so we return a clear user-facing error.
    let lopdf_doc = lopdf::Document::load_mem(bytes);
    if let Ok(ref doc) = lopdf_doc {
        if doc.is_encrypted() {
            return Err(LexoraError::Ingestion(
                "PDF is password-protected / encrypted and cannot be analyzed offline".into(),
            ));
        }
    }

    // Primary path: layout-aware page-by-page extraction via `pdf-extract`
    if let Ok(raw_pages) = pdf_extract::extract_text_from_mem_by_pages(bytes) {
        let mut pages_out = Vec::with_capacity(raw_pages.len());
        let mut total_chars = 0usize;
        for (idx, raw) in raw_pages.into_iter().enumerate() {
            let cleaned = clean_extracted_text(&raw);
            total_chars += cleaned.len();
            pages_out.push(ExtractedPage {
                page_number: (idx + 1) as u32,
                text: cleaned,
            });
        }
        if total_chars > 0 {
            return Ok(pages_out);
        }
    }

    // Fallback path: lopdf page-by-page extraction
    match lopdf_doc {
        Ok(doc) => {
            let page_map = doc.get_pages();
            let mut page_nums: Vec<u32> = page_map.keys().copied().collect();
            page_nums.sort_unstable();

            let mut pages_out = Vec::with_capacity(page_nums.len());
            for pnum in page_nums {
                let raw = doc.extract_text(&[pnum]).unwrap_or_default();
                pages_out.push(ExtractedPage {
                    page_number: pnum,
                    text: clean_extracted_text(&raw),
                });
            }
            if pages_out.is_empty() {
                return Err(LexoraError::Ingestion("PDF has zero readable pages".into()));
            }
            Ok(pages_out)
        }
        Err(err) => Err(LexoraError::Ingestion(format!(
            "failed to parse PDF: {err}"
        ))),
    }
}

fn split_text_into_sections(text: &str) -> Vec<ExtractedPage> {
    // Split plain text / markdown into chunks of ~2500 chars by paragraph boundaries
    let mut pages = Vec::new();
    let mut current = String::new();
    let mut page_num = 1u32;

    for para in text.split("\n\n") {
        let p = para.trim();
        if p.is_empty() {
            continue;
        }
        if !current.is_empty() && current.len() + p.len() > 2500 {
            pages.push(ExtractedPage {
                page_number: page_num,
                text: current.trim().to_string(),
            });
            current.clear();
            page_num += 1;
        }
        if !current.is_empty() {
            current.push_str("\n\n");
        }
        current.push_str(p);
    }

    if !current.trim().is_empty() {
        pages.push(ExtractedPage {
            page_number: page_num,
            text: current.trim().to_string(),
        });
    }

    pages
}

fn clean_extracted_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut prev_space = false;
    for ch in raw.chars() {
        if ch == '\r' {
            continue;
        }
        if ch == '\n' {
            out.push('\n');
            prev_space = false;
        } else if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else if !ch.is_control() {
            out.push(ch);
            prev_space = false;
        }
    }
    out.trim().to_string()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}
