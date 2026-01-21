//! AS-compatible memory helpers.
//!
//! Provides a no-std bump allocator and AssemblyScript-compatible object layout
//! for strings and byte arrays. The non-wasm implementation is a stub used
//! only for host-side builds (tests/docs).
//!
//! # Example
//! ```rust,no_run
//! use massa_sc_sdk::memory::{alloc_string, read_string};
//!
//! let ptr = alloc_string("hello");
//! let value = read_string(ptr);
//! # let _ = value;
//! ```

#[cfg(not(target_arch = "wasm32"))]
extern crate std;

#[cfg(target_arch = "wasm32")]
mod imp {
    use alloc::string::String;
    use alloc::vec::Vec;
    use core::alloc::{GlobalAlloc, Layout};
    use core::sync::atomic::{AtomicUsize, Ordering};

    const AS_HEADER_SIZE: usize = 8;
    const WASM_PAGE_SIZE: usize = 65536;
    const CLASS_ID_BUFFER: u32 = 1;
    const CLASS_ID_STRING: u32 = 2;

    unsafe extern "C" {
        static __heap_base: u8;
    }

    static HEAP_PTR: AtomicUsize = AtomicUsize::new(0);

    /// Simple bump allocator used for AS-compatible allocations in WASM.
    pub struct BumpAlloc;

    unsafe impl GlobalAlloc for BumpAlloc {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            unsafe { alloc_raw(layout.size(), layout.align()) }
        }

        unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
    }

    #[global_allocator]
    static GLOBAL_ALLOCATOR: BumpAlloc = BumpAlloc;

    fn heap_base() -> usize {
        unsafe { &__heap_base as *const u8 as usize }
    }

    fn align_up(value: usize, align: usize) -> usize {
        let mask = align.saturating_sub(1);
        (value + mask) & !mask
    }

    fn ensure_capacity(end: usize) {
        let current_pages = core::arch::wasm32::memory_size(0) as usize;
        let current_bytes = current_pages * WASM_PAGE_SIZE;
        if end <= current_bytes {
            return;
        }
        let needed = end - current_bytes;
        let additional_pages = (needed + WASM_PAGE_SIZE - 1) / WASM_PAGE_SIZE;
        let prev = core::arch::wasm32::memory_grow::<0>(additional_pages);
        if prev == usize::MAX {
            core::arch::wasm32::unreachable();
        }
    }

    unsafe fn alloc_raw(size: usize, align: usize) -> *mut u8 {
        let base = heap_base();
        let mut current = HEAP_PTR.load(Ordering::Relaxed);
        if current == 0 {
            current = base;
        }
        let aligned = align_up(current, align.max(1));
        let end = aligned.saturating_add(size);
        ensure_capacity(end);
        HEAP_PTR.store(end, Ordering::Relaxed);
        aligned as *mut u8
    }

    /// Allocate an AS ArrayBuffer and copy bytes into it.
    pub fn alloc_buffer(bytes: &[u8]) -> i32 {
        let ptr = alloc_as_object(bytes.len(), CLASS_ID_BUFFER);
        unsafe {
            let dest = ptr as *mut u8;
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), dest, bytes.len());
        }
        ptr as i32
    }

    /// Allocate an AS String from a UTF-8 Rust string.
    pub fn alloc_string(value: &str) -> i32 {
        let utf16: Vec<u16> = value.encode_utf16().collect();
        let byte_len = utf16.len() * 2;
        let ptr = alloc_as_object(byte_len, CLASS_ID_STRING);
        unsafe {
            let dest = ptr as *mut u16;
            core::ptr::copy_nonoverlapping(utf16.as_ptr(), dest, utf16.len());
        }
        ptr as i32
    }

    /// Read an AS ArrayBuffer into a Rust `Vec<u8>`.
    pub fn read_buffer(ptr: i32) -> Vec<u8> {
        if ptr <= 0 {
            return Vec::new();
        }
        let size = unsafe { read_object_size(ptr as usize) };
        if size == 0 {
            return Vec::new();
        }
        let mut out = Vec::with_capacity(size);
        out.resize(size, 0u8);
        unsafe {
            let src = ptr as *const u8;
            core::ptr::copy_nonoverlapping(src, out.as_mut_ptr(), size);
        }
        out
    }

    /// Read an AS String into a Rust String.
    pub fn read_string(ptr: i32) -> String {
        if ptr <= 0 {
            return String::new();
        }
        let size_bytes = unsafe { read_object_size(ptr as usize) };
        if size_bytes == 0 {
            return String::new();
        }
        let len = size_bytes / 2;
        let mut utf16 = Vec::with_capacity(len);
        utf16.resize(len, 0u16);
        unsafe {
            let src = ptr as *const u16;
            core::ptr::copy_nonoverlapping(src, utf16.as_mut_ptr(), len);
        }
        core::char::decode_utf16(utf16.into_iter())
            .map(|r| r.unwrap_or(core::char::REPLACEMENT_CHARACTER))
            .collect()
    }

    /// Read AS object header (class id, byte length).
    pub fn read_object_header(ptr: i32) -> (u32, u32) {
        if ptr <= 0 {
            return (0, 0);
        }
        unsafe {
            (
                read_object_id(ptr as usize),
                read_object_size(ptr as usize) as u32,
            )
        }
    }

    fn alloc_as_object(size: usize, class_id: u32) -> *mut u8 {
        let total = size.saturating_add(AS_HEADER_SIZE);
        let raw = unsafe { alloc_raw(total, 8) } as usize;
        let data_ptr = raw + AS_HEADER_SIZE;
        unsafe {
            write_u32(raw, class_id);
            write_u32(raw + 4, size as u32);
        }
        data_ptr as *mut u8
    }

    unsafe fn read_object_size(ptr: usize) -> usize {
        if ptr < 4 {
            return 0;
        }
        let size_ptr = (ptr - 4) as *const u8;
        let mut bytes = [0u8; 4];
        unsafe { core::ptr::copy_nonoverlapping(size_ptr, bytes.as_mut_ptr(), 4) };
        u32::from_le_bytes(bytes) as usize
    }

    unsafe fn read_object_id(ptr: usize) -> u32 {
        if ptr < 8 {
            return 0;
        }
        let id_ptr = (ptr - 8) as *const u8;
        let mut bytes = [0u8; 4];
        unsafe { core::ptr::copy_nonoverlapping(id_ptr, bytes.as_mut_ptr(), 4) };
        u32::from_le_bytes(bytes)
    }

    unsafe fn write_u32(addr: usize, value: u32) {
        let bytes = value.to_le_bytes();
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, 4) };
    }

    /// AS runtime allocation entry point.
    #[unsafe(no_mangle)]
    pub extern "C" fn __new(size: i32, class_id: i32) -> i32 {
        if size <= 0 {
            return alloc_as_object(0, class_id as u32) as i32;
        }
        alloc_as_object(size as usize, class_id as u32) as i32
    }

    /// AS runtime pin entry point (no-op).
    #[unsafe(no_mangle)]
    pub extern "C" fn __pin(ptr: i32) -> i32 {
        ptr
    }

    /// AS runtime unpin entry point (no-op).
    #[unsafe(no_mangle)]
    pub extern "C" fn __unpin(_ptr: i32) {}

    /// AS runtime GC entry point (no-op).
    #[unsafe(no_mangle)]
    pub extern "C" fn __collect() {}
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use alloc::string::String;
    use alloc::vec::Vec;

    /// Allocate an AS ArrayBuffer and copy bytes into it.
    pub fn alloc_buffer(_bytes: &[u8]) -> i32 {
        0
    }

    /// Allocate an AS String from a UTF-8 Rust string.
    pub fn alloc_string(_value: &str) -> i32 {
        0
    }

    /// Read an AS ArrayBuffer into a Rust `Vec<u8>`.
    pub fn read_buffer(_ptr: i32) -> Vec<u8> {
        Vec::new()
    }

    /// Read an AS String into a Rust String.
    pub fn read_string(_ptr: i32) -> String {
        String::new()
    }

    /// Read AS object header (class id, byte length).
    pub fn read_object_header(_ptr: i32) -> (u32, u32) {
        (0, 0)
    }
}

pub use imp::*;
