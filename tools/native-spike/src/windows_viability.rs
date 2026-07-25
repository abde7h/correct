//! Read-only Windows evidence that deliberately cannot authorize capture.

/// A foreground window observation contains only window/process identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowIdentity {
    pub handle: usize,
    pub process_id: u32,
}

/// Public clipboard sequence metadata proves ordering, not operation ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttributionAuthority {
    Unavailable,
}

/// The probe has no accepted state: public Windows observations cannot bind Copy to clipboard data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsViabilityOutcome {
    Inconclusive {
        foreground: WindowIdentity,
        clipboard_sequence: u32,
        attribution: AttributionAuthority,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowsProbeError {
    ForegroundWindowUnavailable,
    ForegroundProcessUnavailable,
    ClipboardSequenceUnavailable,
    UnsupportedHost,
}

/// Classifies non-payload observations as insufficient for capture authority.
///
/// This type deliberately has no `CaptureReceipt`, Copy dispatch, clipboard-open, or clipboard-read path.
pub fn classify_windows_observation(
    foreground: WindowIdentity,
    clipboard_sequence: u32,
) -> WindowsViabilityOutcome {
    WindowsViabilityOutcome::Inconclusive {
        foreground,
        clipboard_sequence,
        attribution: AttributionAuthority::Unavailable,
    }
}

/// Reads public Windows metadata without opening, reading, or changing clipboard contents.
#[cfg(windows)]
pub fn observe_windows_viability() -> Result<WindowsViabilityOutcome, WindowsProbeError> {
    let handle = unsafe { GetForegroundWindow() };
    if handle == 0 {
        return Err(WindowsProbeError::ForegroundWindowUnavailable);
    }

    let mut process_id = 0;
    let thread_id = unsafe { GetWindowThreadProcessId(handle, &mut process_id) };
    if thread_id == 0 || process_id == 0 {
        return Err(WindowsProbeError::ForegroundProcessUnavailable);
    }

    let clipboard_sequence = unsafe { GetClipboardSequenceNumber() };
    if clipboard_sequence == 0 {
        return Err(WindowsProbeError::ClipboardSequenceUnavailable);
    }

    Ok(classify_windows_observation(
        WindowIdentity {
            handle: handle as usize,
            process_id,
        },
        clipboard_sequence,
    ))
}

#[cfg(not(windows))]
pub fn observe_windows_viability() -> Result<WindowsViabilityOutcome, WindowsProbeError> {
    Err(WindowsProbeError::UnsupportedHost)
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(window: isize, process_id: *mut u32) -> u32;
    fn GetClipboardSequenceNumber() -> u32;
}
