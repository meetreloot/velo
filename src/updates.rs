//! Update check against GitHub Releases via WinINet (no extra dependencies).
use serde_json::{json, Value};
use windows_sys::Win32::Networking::WinInet::{
    InternetCloseHandle, InternetOpenUrlW, InternetOpenW, InternetReadFile, InternetSetOptionW,
    INTERNET_FLAG_NO_COOKIES, INTERNET_FLAG_RELOAD, INTERNET_FLAG_SECURE,
    INTERNET_OPEN_TYPE_PRECONFIG, INTERNET_OPTION_CONNECT_TIMEOUT, INTERNET_OPTION_RECEIVE_TIMEOUT,
    INTERNET_OPTION_SEND_TIMEOUT,
};

const URL: &str = "https://api.github.com/repos/meetreloot/velo/releases/latest";
const LIMIT: usize = 64 * 1024;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn version(s: &str) -> Option<(u64, u64, u64)> {
    let mut parts = s.trim_start_matches('v').split('.');
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

fn fetch() -> Result<String, String> {
    unsafe {
        let agent = wide(concat!("Velo/", env!("CARGO_PKG_VERSION")));
        let internet = InternetOpenW(
            agent.as_ptr(),
            INTERNET_OPEN_TYPE_PRECONFIG,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if internet.is_null() {
            return Err("Cannot initialize the network stack".into());
        }
        let timeout: u32 = 10_000;
        for option in [
            INTERNET_OPTION_CONNECT_TIMEOUT,
            INTERNET_OPTION_SEND_TIMEOUT,
            INTERNET_OPTION_RECEIVE_TIMEOUT,
        ] {
            InternetSetOptionW(internet, option, &timeout as *const u32 as *const _, 4);
        }
        let url = wide(URL);
        let request = InternetOpenUrlW(
            internet,
            url.as_ptr(),
            std::ptr::null(),
            0,
            INTERNET_FLAG_RELOAD | INTERNET_FLAG_SECURE | INTERNET_FLAG_NO_COOKIES,
            0,
        );
        if request.is_null() {
            InternetCloseHandle(internet);
            return Err("Cannot reach GitHub".into());
        }
        let mut body = Vec::new();
        let mut buffer = [0u8; 8192];
        loop {
            let mut read = 0u32;
            let ok = InternetReadFile(
                request,
                buffer.as_mut_ptr() as *mut _,
                buffer.len() as u32,
                &mut read,
            );
            if ok == 0 {
                InternetCloseHandle(request);
                InternetCloseHandle(internet);
                return Err("Download interrupted".into());
            }
            if read == 0 {
                break;
            }
            body.extend_from_slice(&buffer[..read as usize]);
            if body.len() > LIMIT {
                break;
            }
        }
        InternetCloseHandle(request);
        InternetCloseHandle(internet);
        String::from_utf8(body).map_err(|_| "Invalid response encoding".to_string())
    }
}

pub fn check() -> Value {
    let current = env!("CARGO_PKG_VERSION");
    let body = match fetch() {
        Ok(body) => body,
        Err(e) => return json!({"error": e}),
    };
    let release: Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(_) => return json!({"error": "Unexpected response from GitHub"}),
    };
    let Some(tag) = release["tag_name"].as_str() else {
        return json!({"error": "No published release found"});
    };
    match (version(current), version(tag)) {
        (Some(a), Some(b)) => {
            json!({"current": current, "latest": tag.trim_start_matches('v'), "update": b > a})
        }
        _ => json!({"error": "Unrecognized version format"}),
    }
}

#[test]
fn compares_versions() {
    assert!(version("v0.3.0") > version("0.2.9"));
    assert_eq!(version("0.2.0"), version("v0.2.0"));
    assert!(version("1.0.0") > version("0.99.99"));
    assert_eq!(version("0.2"), None);
    assert_eq!(version("0.2.x"), None);
}
