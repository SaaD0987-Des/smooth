//! Keys to accounts, in the Credential Manager of Windows. They are never written anywhere else.
use windows::core::{Result, HSTRING, PWSTR};
use windows::Win32::Security::Credentials::{CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC};

/// What it is called there.
fn target(service: &str) -> HSTRING {
    HSTRING::from(format!("Smooth/{service}"))
}

/// Keep a key; an older one for the same service is replaced.
pub fn keep(service: &str, key: &str) -> Result<()> {
    let (target, user) = (target(service), HSTRING::from("Smooth"));
    let c = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target.as_ptr() as _),
        CredentialBlobSize: key.len() as u32,
        CredentialBlob: key.as_ptr() as _,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        UserName: PWSTR(user.as_ptr() as _),
        ..Default::default()
    };
    // SAFETY: everything it points to outlives the call, which only reads it.
    unsafe { CredWriteW(&c, 0) }
}
pub fn read(service: &str) -> Option<String> {
    let mut c: *mut CREDENTIALW = std::ptr::null_mut();
    unsafe {
        CredReadW(&target(service), CRED_TYPE_GENERIC, None, &mut c).ok()?;
        let (at, len) = ((*c).CredentialBlob, (*c).CredentialBlobSize as usize);
        let key = if at.is_null() { None } else { String::from_utf8(std::slice::from_raw_parts(at, len).to_vec()).ok() };
        CredFree(c as _);
        key.filter(|k| !k.is_empty())
    }
}
/// Delete a key. `true` when there is none any more.
pub fn forget(service: &str) -> bool {
    unsafe {
        let _ = CredDeleteW(&target(service), CRED_TYPE_GENERIC, None);
    }
    read(service).is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_key_is_kept_until_it_is_forgotten() {
        let service = format!("test-{}", std::process::id());
        assert_eq!(read(&service), None);
        // Some build machines run without a place for credentials.
        if keep(&service, "one").is_err() {
            return;
        }
        assert_eq!(read(&service).as_deref(), Some("one"));
        keep(&service, "two").unwrap();
        assert_eq!(read(&service).as_deref(), Some("two"));
        assert!(forget(&service) && forget(&service));
    }
}
