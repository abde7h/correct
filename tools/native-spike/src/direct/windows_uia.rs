//! Windows UIA selection reads. Ordinary UIA is deliberately non-writable.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Unavailable {
    Access,
    ProviderError,
    Secure,
    Protected,
    Elevated,
    Unsupported,
    ReadOnly,
    BindingChanged,
    Source,
    Focus,
    Pattern,
    Selection,
    Range,
    Text,
    Post,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WriteCapability {
    UnavailableNonAtomic,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub write: WriteCapability,
}

fn payload<T>(
    gate: Result<(), Unavailable>,
    reader: impl FnOnce() -> Result<T, Unavailable>,
) -> Result<T, Unavailable> {
    gate?;
    reader()
}

fn post_valid(check: [bool; 6]) -> bool {
    check.into_iter().all(|same| same)
}

#[cfg(windows)]
mod platform {
    use super::{Receipt, Unavailable, WriteCapability};
    use std::mem::{size_of, size_of_val};
    use windows::core::Owned;
    use windows::Win32::{
        Foundation::HANDLE,
        Security::{
            GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, TokenElevation,
            TokenIntegrityLevel, TOKEN_ELEVATION, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
        },
        System::{
            Com::{CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED},
            SystemServices::SECURITY_MANDATORY_MEDIUM_RID,
            Threading::{
                GetProcessInformation, OpenProcess, OpenProcessToken, ProcessProtectionLevelInfo,
                PROCESS_PROTECTION_LEVEL_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
                PROTECTION_LEVEL_NONE,
            },
        },
        UI::{
            Accessibility::{
                CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationTextPattern,
                IUIAutomationTextRange, UIA_TextPatternId,
            },
            WindowsAndMessaging::GetForegroundWindow,
        },
    };

    struct Binding {
        source: Fingerprint,
        focus: Fingerprint,
        range: IUIAutomationTextRange,
        text: String,
    }
    struct Fingerprint {
        pid: i32,
        hwnd: isize,
        control: i32,
        automation_id: windows::core::BSTR,
    }
    impl PartialEq for Fingerprint {
        fn eq(&self, other: &Self) -> bool {
            self.pid == other.pid
                && self.hwnd == other.hwnd
                && self.control == other.control
                && self.automation_id == other.automation_id
        }
    }

    pub fn read(expected_pid: Option<u32>, expected: Option<&str>) -> Result<Receipt, Unavailable> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|_| Unavailable::ProviderError)?;
        }
        let result = unsafe { transaction(expected_pid, expected) };
        unsafe {
            CoUninitialize();
        };
        result
    }
    unsafe fn transaction(
        expected_pid: Option<u32>,
        expected: Option<&str>,
    ) -> Result<Receipt, Unavailable> {
        let automation: IUIAutomation =
            windows::Win32::System::Com::CoCreateInstance(&CUIAutomation, None, CLSCTX_ALL)
                .map_err(|_| Unavailable::ProviderError)?;
        let source = automation
            .ElementFromHandle(GetForegroundWindow())
            .map_err(|_| Unavailable::Source)?;
        let focus = automation
            .GetFocusedElement()
            .map_err(|_| Unavailable::Focus)?;
        let binding = bind(&source, &focus, expected_pid)?;
        let post_source = automation
            .ElementFromHandle(GetForegroundWindow())
            .map_err(|_| Unavailable::Post)?;
        let post_focus = automation
            .GetFocusedElement()
            .map_err(|_| Unavailable::Post)?;
        let post = bind(&post_source, &post_focus, expected_pid)?;
        let same_range = binding
            .range
            .Compare(&post.range)
            .map_err(|_| Unavailable::Post)?
            .as_bool();
        // source, focus, provider, target, range, and transient text must remain identical.
        if !super::post_valid([
            binding.source == post.source,
            binding.focus == post.focus,
            post.source.pid == post.focus.pid,
            expected_pid.is_none_or(|pid| post.focus.pid == pid as i32),
            same_range,
            binding.text == post.text,
        ]) {
            return Err(Unavailable::BindingChanged);
        }
        if !expected.is_none_or(|value| binding.text == value) {
            return Err(Unavailable::BindingChanged);
        }
        let _ = binding.text; // dropped immediately after the payload-free receipt is constructed.
        Ok(Receipt {
            write: WriteCapability::UnavailableNonAtomic,
        })
    }
    unsafe fn bind(
        source: &IUIAutomationElement,
        focus: &IUIAutomationElement,
        expected_pid: Option<u32>,
    ) -> Result<Binding, Unavailable> {
        let source_pid = source.CurrentProcessId().map_err(|_| Unavailable::Source)?;
        let focus_pid = focus.CurrentProcessId().map_err(|_| Unavailable::Focus)?;
        let authority = if source_pid != focus_pid {
            Err(Unavailable::BindingChanged)
        } else {
            process_authority(focus_pid, expected_pid)
        };
        super::payload(authority, || Ok(()))?;
        let secure = focus
            .CurrentIsPassword()
            .map_err(|_| Unavailable::ProviderError)?
            .as_bool();
        super::payload(
            (!secure).then_some(()).ok_or(Unavailable::Secure),
            || Ok(()),
        )?;
        let pattern: IUIAutomationTextPattern = focus
            .GetCurrentPatternAs(UIA_TextPatternId)
            .map_err(|_| Unavailable::Pattern)?;
        let ranges = pattern.GetSelection().map_err(|_| Unavailable::Selection)?;
        let one = ranges.Length().map_err(|_| Unavailable::Selection)? == 1;
        let (source, focus) = (fingerprint(source)?, fingerprint(focus)?);
        let (range, text) =
            super::payload(one.then_some(()).ok_or(Unavailable::Unsupported), || {
                let range = ranges.GetElement(0).map_err(|_| Unavailable::Range)?;
                let text = range
                    .GetText(-1)
                    .map_err(|_| Unavailable::Text)?
                    .to_string();
                Ok((range, text))
            })?;
        if text.is_empty() {
            return Err(Unavailable::Unsupported);
        }
        Ok(Binding {
            source,
            focus,
            range,
            text,
        })
    }
    unsafe fn process_authority(pid: i32, expected: Option<u32>) -> Result<(), Unavailable> {
        let pid = u32::try_from(pid).map_err(|_| Unavailable::Access)?;
        if expected.is_some_and(|owned| owned != pid) {
            return Err(Unavailable::Source);
        }
        let process = Owned::new(
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid)
                .map_err(|_| Unavailable::Access)?,
        );
        let mut protection = PROCESS_PROTECTION_LEVEL_INFORMATION::default();
        GetProcessInformation(
            *process,
            ProcessProtectionLevelInfo,
            (&mut protection as *mut PROCESS_PROTECTION_LEVEL_INFORMATION).cast(),
            size_of::<PROCESS_PROTECTION_LEVEL_INFORMATION>() as u32,
        )
        .map_err(|_| Unavailable::Access)?;
        if protection.ProtectionLevel != PROTECTION_LEVEL_NONE {
            return Err(Unavailable::Protected);
        }
        let mut raw_token = HANDLE::default();
        OpenProcessToken(*process, TOKEN_QUERY, &mut raw_token).map_err(|_| Unavailable::Access)?;
        let token = Owned::new(raw_token);
        let mut elevation = TOKEN_ELEVATION::default();
        let mut used = 0;
        GetTokenInformation(
            *token,
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut used,
        )
        .map_err(|_| Unavailable::Access)?;
        if elevation.TokenIsElevated != 0 {
            return Err(Unavailable::Elevated);
        }
        let mut aligned = vec![0usize; 32];
        GetTokenInformation(
            *token,
            TokenIntegrityLevel,
            Some(aligned.as_mut_ptr().cast()),
            size_of_val(aligned.as_slice()) as u32,
            &mut used,
        )
        .map_err(|_| Unavailable::Access)?;
        if (used as usize) < size_of::<TOKEN_MANDATORY_LABEL>() {
            return Err(Unavailable::Unsupported);
        }
        let label = &*(aligned.as_ptr() as *const TOKEN_MANDATORY_LABEL);
        let sid = label.Label.Sid;
        if sid.is_invalid() {
            return Err(Unavailable::Unsupported);
        }
        let count = GetSidSubAuthorityCount(sid);
        if count.is_null() || *count == 0 {
            return Err(Unavailable::Unsupported);
        }
        let rid = GetSidSubAuthority(sid, u32::from(*count - 1));
        if rid.is_null() || *rid != SECURITY_MANDATORY_MEDIUM_RID as u32 {
            return if !rid.is_null() && *rid > SECURITY_MANDATORY_MEDIUM_RID as u32 {
                Err(Unavailable::Elevated)
            } else {
                Err(Unavailable::Unsupported)
            };
        }
        Ok(())
    }
    unsafe fn fingerprint(element: &IUIAutomationElement) -> Result<Fingerprint, Unavailable> {
        Ok(Fingerprint {
            pid: element
                .CurrentProcessId()
                .map_err(|_| Unavailable::ProviderError)?,
            hwnd: element
                .CurrentNativeWindowHandle()
                .map_err(|_| Unavailable::ProviderError)?
                .0 as isize,
            control: element
                .CurrentControlType()
                .map_err(|_| Unavailable::ProviderError)?
                .0,
            automation_id: element
                .CurrentAutomationId()
                .map_err(|_| Unavailable::ProviderError)?,
        })
    }
}

#[cfg(windows)]
pub fn read() -> Result<Receipt, Unavailable> {
    platform::read(None, None)
}
#[cfg(windows)]
pub fn read_owned(expected_pid: u32, expected: &str) -> Result<Receipt, Unavailable> {
    platform::read(Some(expected_pid), Some(expected))
}
#[cfg(not(windows))]
pub fn read() -> Result<Receipt, Unavailable> {
    Err(Unavailable::Unsupported)
}
#[cfg(not(windows))]
pub fn read_owned(_: u32, _: &str) -> Result<Receipt, Unavailable> {
    Err(Unavailable::Unsupported)
}
#[cfg(test)]
#[path = "windows_uia_test.rs"]
mod windows_uia_test;
