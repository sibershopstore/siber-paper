//! Default PDF app registration on macOS through `NSWorkspace`.

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSBundle, NSError, NSString};
use objc2_uniform_type_identifiers::UTType;
use std::sync::mpsc;
use std::time::Duration;

/// Recent macOS versions ask the user to confirm the change, so leave time to answer.
const CONFIRM_TIMEOUT: Duration = Duration::from_secs(300);

fn pdf_type() -> Option<Retained<UTType>> {
    UTType::typeWithIdentifier(&NSString::from_str("com.adobe.pdf"))
}

/// Whether PDFs open in this app. Compares bundle identifiers, because Launch Services may
/// resolve to another copy of the same app.
pub fn is_default() -> bool {
    let Some(own_id) = NSBundle::mainBundle().bundleIdentifier() else {
        return false;
    };
    pdf_type()
        .and_then(|pdf| NSWorkspace::sharedWorkspace().URLForApplicationToOpenContentType(&pdf))
        .and_then(|url| NSBundle::bundleWithURL(&url))
        .and_then(|bundle| bundle.bundleIdentifier())
        .is_some_and(|id| id.to_string().eq_ignore_ascii_case(&own_id.to_string()))
}

/// Make this app the default for PDFs and wait for the system to finish. Returns `false` when
/// the change was declined, failed, or the app does not run from an `.app` bundle.
/// Blocks, so it must not run on the main thread.
pub fn set_default() -> bool {
    let bundle = NSBundle::mainBundle();
    if bundle.bundleIdentifier().is_none() {
        return false;
    }
    let Some(pdf) = pdf_type() else {
        return false;
    };
    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(move |error: *mut NSError| {
        let _ = tx.send(error.is_null());
    });
    NSWorkspace::sharedWorkspace().setDefaultApplicationAtURL_toOpenContentType_completionHandler(
        &bundle.bundleURL(),
        &pdf,
        Some(&done),
    );
    if rx.recv_timeout(CONFIRM_TIMEOUT) == Ok(false) {
        return false;
    }
    // Launch Services can take a moment to report the new handler.
    for _ in 0..10 {
        if is_default() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::{is_default, pdf_type, set_default};

    #[test]
    fn pdf_type_is_known_to_the_system() {
        assert!(pdf_type().is_some());
    }

    /// The test binary is not an app bundle, so it must never touch the user's settings.
    #[test]
    fn unbundled_binary_is_not_default_and_changes_nothing() {
        assert!(!is_default());
        assert!(!set_default());
    }
}
