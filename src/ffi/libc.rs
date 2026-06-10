use core::ffi::{c_char, c_void};

unsafe extern "C" {
    pub fn printf(fmt: *const c_char, ...) -> i32;
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn realloc(ptr: *const c_void, size: usize) -> *const c_void;
    pub fn free(ptr: *const c_void);
    pub fn rand() -> i32;
}

pub unsafe fn realloc_mut<T>(ptr: *const T, size: usize) -> *mut T {
    unsafe { realloc(ptr as *mut c_void, size) as *mut T }
}

pub unsafe fn free_mut<T>(ptr: *const T) {
    unsafe { free(ptr as *mut c_void) }
}
