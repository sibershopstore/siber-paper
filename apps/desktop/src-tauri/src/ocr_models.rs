//! Download of the optional PP-OCR Arabic-script model pack (`ocr-models-v1`).
//!
//! Files land in the per-user models folder ([`pdf_core::ppocr_user_models_dir`])
//! as `<name>.part` first and are renamed into place only after their size and
//! embedded SHA-256 match, so a partial or corrupt download never looks installed.
//! Already-verified files are skipped, which makes the same command act as a
//! repair/update for a missing or damaged file.

use pdf_core::PpocrPackStatus;
#[cfg(not(target_os = "android"))]
use pdf_core::{
    PPOCR_MODELS_URL, PPOCR_PACK_SHA256, PPOCR_PACK_SIZES, PPOCR_PACK_TOTAL_BYTES,
    ppocr_pack_status, ppocr_user_models_dir, verify_ppocr_file,
};
#[cfg(not(target_os = "android"))]
use serde::Serialize;
#[cfg(not(target_os = "android"))]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(not(target_os = "android"))]
static DOWNLOAD_IN_PROGRESS: AtomicBool = AtomicBool::new(false);
#[cfg(not(target_os = "android"))]
static CANCEL_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Progress payload for the `ocr-models-progress` event. `downloaded` counts the
/// whole pack (verified files already on disk included), `total` is the full
/// pack size, so the UI can show one percentage across all three files.
#[cfg(not(target_os = "android"))]
#[derive(Debug, Clone, Serialize)]
struct OcrModelsProgress {
    stage: &'static str,
    file: String,
    downloaded: u64,
    total: u64,
}

/// Resets the single-download guard however the command ends.
#[cfg(not(target_os = "android"))]
struct DownloadGuard;

#[cfg(not(target_os = "android"))]
impl Drop for DownloadGuard {
    fn drop(&mut self) {
        DOWNLOAD_IN_PROGRESS.store(false, Ordering::SeqCst);
    }
}

#[cfg(not(target_os = "android"))]
fn build_client() -> Result<reqwest::Client, String> {
    let ua = format!("SiberPaper/{}", env!("CARGO_PKG_VERSION"));
    reqwest::Client::builder()
        .user_agent(ua)
        .redirect(reqwest::redirect::Policy::limited(10))
        .connect_timeout(std::time::Duration::from_secs(15))
        // Generous whole-request cap: the largest model is about 8 MB and a
        // slow connection must not abort an otherwise healthy download.
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

/// Download (or repair) the PP-OCR model pack into the per-user models folder,
/// emitting `ocr-models-progress` events. Returns the pack status afterwards.
/// Cancellation via [`cmd_cancel_ppocr_download`] fails with the exact error
/// string `"cancelled"` so the UI can localize it.
#[cfg(not(target_os = "android"))]
#[tauri::command]
pub async fn cmd_download_ppocr_pack(app: tauri::AppHandle) -> Result<PpocrPackStatus, String> {
    use futures_util::StreamExt;
    use sha2::{Digest, Sha256};
    use std::io::Write;
    use tauri::Emitter;

    if DOWNLOAD_IN_PROGRESS.swap(true, Ordering::SeqCst) {
        return Err("An OCR model pack download is already in progress.".to_string());
    }
    let _guard = DownloadGuard;
    CANCEL_REQUESTED.store(false, Ordering::SeqCst);

    let dir = ppocr_user_models_dir()
        .ok_or_else(|| "Could not determine the per-user OCR models folder.".to_string())?;
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let client = build_client()?;

    let emit = |stage: &'static str, file: &str, downloaded: u64| {
        let _ = app.emit(
            "ocr-models-progress",
            OcrModelsProgress {
                stage,
                file: file.to_string(),
                downloaded,
                total: PPOCR_PACK_TOTAL_BYTES,
            },
        );
    };

    let mut completed: u64 = 0;
    for ((name, expected_sha), (_, expected_size)) in
        PPOCR_PACK_SHA256.iter().zip(PPOCR_PACK_SIZES.iter())
    {
        if CANCEL_REQUESTED.load(Ordering::SeqCst) {
            return Err("cancelled".to_string());
        }
        let dest = dir.join(name);
        if dest.is_file() && verify_ppocr_file(&dest, expected_sha) {
            completed = completed.saturating_add(*expected_size);
            emit("downloading", name, completed);
            continue;
        }

        let url = format!("{PPOCR_MODELS_URL}/{name}");
        let resp = client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Download of {name} failed: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!(
                "Download of {name} returned HTTP {}",
                resp.status()
            ));
        }
        if let Some(len) = resp.content_length()
            && len != *expected_size
        {
            return Err(format!(
                "Unexpected size for {name}: expected {expected_size} bytes, server reported {len} bytes."
            ));
        }

        let part = dir.join(format!("{name}.part"));
        let mut file = std::fs::File::create(&part)
            .map_err(|e| format!("Could not create {}: {e}", part.display()))?;
        let mut hasher = Sha256::new();
        let mut file_downloaded: u64 = 0;
        let mut stream = resp.bytes_stream();
        emit("downloading", name, completed);
        while let Some(chunk_res) = stream.next().await {
            if CANCEL_REQUESTED.load(Ordering::SeqCst) {
                drop(file);
                let _ = std::fs::remove_file(&part);
                return Err("cancelled".to_string());
            }
            let chunk = chunk_res.map_err(|e| {
                let _ = std::fs::remove_file(&part);
                format!("Download of {name} was interrupted: {e}")
            })?;
            file_downloaded = file_downloaded.saturating_add(chunk.len() as u64);
            if file_downloaded > *expected_size {
                drop(file);
                let _ = std::fs::remove_file(&part);
                return Err(format!(
                    "Download of {name} exceeded expected size ({expected_size} bytes) and was discarded."
                ));
            }
            hasher.update(&chunk);
            file.write_all(&chunk).map_err(|e| {
                let _ = std::fs::remove_file(&part);
                format!("Could not write {}: {e}", part.display())
            })?;
            emit(
                "downloading",
                name,
                completed.saturating_add(file_downloaded.min(*expected_size)),
            );
        }
        file.flush().map_err(|e| {
            let _ = std::fs::remove_file(&part);
            format!("Could not write {}: {e}", part.display())
        })?;
        drop(file);

        emit("verifying", name, completed.saturating_add(*expected_size));
        let actual_sha = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        if file_downloaded != *expected_size || actual_sha != *expected_sha {
            let _ = std::fs::remove_file(&part);
            return Err(format!(
                "SHA-256 verification failed for {name}. The download was discarded."
            ));
        }
        // Rename over an existing unverified file is not portable; clear it first.
        if dest.exists() {
            std::fs::remove_file(&dest)
                .map_err(|e| format!("Could not replace {}: {e}", dest.display()))?;
        }
        std::fs::rename(&part, &dest)
            .map_err(|e| format!("Could not install {}: {e}", dest.display()))?;
        completed = completed.saturating_add(*expected_size);
        emit("downloading", name, completed);
    }

    emit("done", "", PPOCR_PACK_TOTAL_BYTES);
    Ok(ppocr_pack_status(None))
}

/// Ask a running pack download to stop; the partial `.part` file is removed and
/// the download command fails with `"cancelled"`. No-op when nothing is running.
#[cfg(not(target_os = "android"))]
#[tauri::command]
pub fn cmd_cancel_ppocr_download() {
    if DOWNLOAD_IN_PROGRESS.load(Ordering::SeqCst) {
        CANCEL_REQUESTED.store(true, Ordering::SeqCst);
    }
}

#[cfg(target_os = "android")]
#[tauri::command]
pub async fn cmd_download_ppocr_pack(_app: tauri::AppHandle) -> Result<PpocrPackStatus, String> {
    Err("Downloading the Arabic OCR model pack is not available on Android.".to_string())
}

#[cfg(target_os = "android")]
#[tauri::command]
pub fn cmd_cancel_ppocr_download() {}
