//! C ABI for the 2D shell. No wasm-bindgen, no imports: `alloc`, `call`,
//! `out_len`, `dealloc`. `call` is `village_logic::api::call_json`.

static mut OUT: Vec<u8> = Vec::new();

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// # Safety
/// `ptr` came from `alloc(len)`.
#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(ptr, 0, len));
}

/// # Safety
/// `ptr` holds `len` bytes written by the host after `alloc(len)`.
#[no_mangle]
pub unsafe extern "C" fn call(ptr: *const u8, len: usize) -> *const u8 {
    let input = std::slice::from_raw_parts(ptr, len);
    let text = String::from_utf8_lossy(input);
    let out = village_logic::api::call_json(&text).into_bytes();
    OUT = out;
    (*std::ptr::addr_of!(OUT)).as_ptr()
}

#[no_mangle]
pub extern "C" fn out_len() -> usize {
    unsafe { (*std::ptr::addr_of!(OUT)).len() }
}
