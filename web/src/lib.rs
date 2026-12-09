//! The engine for the web version, as a WebAssembly module with a small C-style interface
//! (no generated glue: see ui/src/lib/engine.ts).
//!
//! Strings go in through memory taken with `zcd_alloc`, and come back as the last output
//! (`zcd_out_ptr` / `zcd_out_len`). Functions return 0 on success and 1 when the output is an error message.
use std::cell::RefCell;
use zcd_core::store::Store;

thread_local! {
    static STORE: RefCell<Option<Store>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn input(ptr: *const u8, len: usize) -> String {
    if len == 0 { return String::new(); }
    // SAFETY: the page wrote `len` bytes at `ptr`, in memory it got from `zcd_alloc`.
    unsafe { String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len)).into_owned() }
}

fn reply(r: Result<String, String>) -> i32 {
    let (code, text) = match r { Ok(t) => (0, t), Err(t) => (1, t) };
    OUT.with(|o| *o.borrow_mut() = text.into_bytes());
    code
}

#[no_mangle]
pub extern "C" fn zcd_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `ptr` and `len` must come from one `zcd_alloc` call.
#[no_mangle]
pub unsafe extern "C" fn zcd_free(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
}

#[no_mangle]
pub extern "C" fn zcd_out_ptr() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }

#[no_mangle]
pub extern "C" fn zcd_out_len() -> usize { OUT.with(|o| o.borrow().len()) }

/// Opens the data saved by the page (an empty string starts fresh).
#[no_mangle]
pub extern "C" fn zcd_open(ptr: *const u8, len: usize) -> i32 {
    reply(Store::from_json(&input(ptr, len)).map(|s| {
        STORE.with(|st| *st.borrow_mut() = Some(s));
        "true".into()
    }))
}

/// Runs one command of the engine's API (see zcd_core::store::Store::call); the output is JSON.
#[no_mangle]
pub extern "C" fn zcd_call(cmd: *const u8, cmd_len: usize, args: *const u8, args_len: usize) -> i32 {
    let cmd = input(cmd, cmd_len);
    let args = input(args, args_len);
    reply(STORE.with(|st| {
        let mut st = st.borrow_mut();
        let store = st.as_mut().ok_or("the engine is not open")?;
        let args: serde_json::Value = if args.is_empty() { serde_json::json!({}) } else { serde_json::from_str(&args).map_err(|e| e.to_string())? };
        store.call(&cmd, &args).map(|v| v.to_string())
    }))
}

/// Everything the page must keep to reopen the same data, as JSON.
#[no_mangle]
pub extern "C" fn zcd_save() -> i32 {
    reply(STORE.with(|st| st.borrow().as_ref().ok_or_else(|| "the engine is not open".to_string())?.to_json()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(cmd: &str, args: &str) -> (i32, String) {
        let c = zcd_call(cmd.as_ptr(), cmd.len(), args.as_ptr(), args.len());
        let out = unsafe { std::slice::from_raw_parts(zcd_out_ptr(), zcd_out_len()) };
        (c, String::from_utf8(out.to_vec()).unwrap())
    }

    #[test]
    fn open_call_save_reopen() {
        assert_eq!(zcd_open(std::ptr::null(), 0), 0);
        assert_eq!(call("onboard", r#"{"language":"fr","boosts":[],"examples":true}"#).0, 0);
        let (c, state) = call("state", "");
        assert_eq!(c, 0);
        assert!(state.contains("\"boss_dps\""));
        assert_eq!(call("nope", "{}").0, 1);
        assert_eq!(zcd_save(), 0);
        let saved = unsafe { std::slice::from_raw_parts(zcd_out_ptr(), zcd_out_len()) }.to_vec();
        assert_eq!(zcd_open(saved.as_ptr(), saved.len()), 0);
        let (_, again) = call("state", "{}");
        assert_eq!(again, state);
    }
}
