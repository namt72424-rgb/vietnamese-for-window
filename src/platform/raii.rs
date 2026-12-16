use std::marker::PhantomData;
use std::sync::atomic::{AtomicIsize, Ordering};

use crate::platform::ffi::{
    CloseClipboard, CloseHandle, CreateCompatibleDC, DeleteDC, DeleteObject, FreeLibrary, GetDC,
    OpenClipboard, RegCloseKey, ReleaseDC, SelectObject, UnhookWinEvent, UnhookWindowsHookEx,
};
use crate::platform::types::{HANDLE, HDC, HGDIOBJ, HHOOK, HKEY, HMODULE, HWINEVENTHOOK, HWND};

pub struct OwnedHandle(HANDLE);

impl OwnedHandle {
    pub fn new(handle: HANDLE) -> Self {
        Self(handle)
    }

    pub fn as_raw(&self) -> HANDLE {
        self.0
    }

    pub fn is_valid(&self) -> bool {
        self.0 != 0 && self.0 != -1
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        if self.0 != 0 && self.0 != -1 {
            // SAFETY: `self.0` is an exclusively owned valid Win32 kernel handle.
            unsafe {
                CloseHandle(self.0);
            }
            self.0 = 0;
        }
    }
}

pub struct OwnedLib(HMODULE);

impl OwnedLib {
    pub fn new(module: HMODULE) -> Self {
        Self(module)
    }

    pub fn as_raw(&self) -> HMODULE {
        self.0
    }
}

impl Drop for OwnedLib {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: `self.0` was obtained from `LoadLibraryW` and is uniquely held by this guard.
            unsafe {
                FreeLibrary(self.0);
            }
            self.0 = 0;
        }
    }
}

pub struct OwnedRegKey(HKEY);

impl OwnedRegKey {
    pub fn new(hkey: HKEY) -> Self {
        Self(hkey)
    }

    pub fn as_raw(&self) -> HKEY {
        self.0
    }
}

impl Drop for OwnedRegKey {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: `self.0` was opened via `RegOpenKeyExW` and is closed once on drop.
            unsafe {
                RegCloseKey(self.0);
            }
            self.0 = 0;
        }
    }
}

pub struct OwnedScreenDc {
    hwnd: HWND,
    hdc: HDC,
}

impl OwnedScreenDc {
    pub fn get(hwnd: HWND) -> Option<Self> {
        // SAFETY: `GetDC` accepts 0 for the virtual screen or a valid `HWND` and returns 0 on failure.
        let hdc = unsafe { GetDC(hwnd) };
        if hdc == 0 {
            None
        } else {
            Some(Self { hwnd, hdc })
        }
    }

    pub fn as_raw(&self) -> HDC {
        self.hdc
    }
}

impl Drop for OwnedScreenDc {
    fn drop(&mut self) {
        if self.hdc != 0 {
            // SAFETY: `self.hdc` came from `GetDC(self.hwnd)` and is released once.
            unsafe {
                ReleaseDC(self.hwnd, self.hdc);
            }
            self.hdc = 0;
        }
    }
}

pub struct OwnedMemDc(HDC);

impl OwnedMemDc {
    pub fn create_compatible(reference_dc: HDC) -> Option<Self> {
        // SAFETY: `CreateCompatibleDC` accepts 0 or a valid `HDC` and returns 0 on allocation failure.
        let hdc = unsafe { CreateCompatibleDC(reference_dc) };
        if hdc == 0 {
            None
        } else {
            Some(Self(hdc))
        }
    }

    pub fn as_raw(&self) -> HDC {
        self.0
    }
}

impl Drop for OwnedMemDc {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: `self.0` is an exclusively owned memory DC created with `CreateCompatibleDC`.
            unsafe {
                DeleteDC(self.0);
            }
            self.0 = 0;
        }
    }
}

pub struct OwnedGdiObj(HGDIOBJ);

impl OwnedGdiObj {
    pub fn new(obj: HGDIOBJ) -> Option<Self> {
        if obj == 0 {
            None
        } else {
            Some(Self(obj))
        }
    }

    pub fn as_raw(&self) -> HGDIOBJ {
        self.0
    }
}

impl Drop for OwnedGdiObj {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: Caller guarantees `self.0` is not currently selected into any active DC when dropped.
            unsafe {
                DeleteObject(self.0);
            }
            self.0 = 0;
        }
    }
}

pub struct SelectedGdiObj<'a> {
    hdc: HDC,
    prev: HGDIOBJ,
    _marker: PhantomData<&'a ()>,
}

impl<'a> SelectedGdiObj<'a> {
    pub fn select(hdc: HDC, obj: HGDIOBJ) -> Self {
        // SAFETY: `hdc` is a valid compatible/paint DC and `obj` outlives this selection guard via `'a`.
        let prev = if hdc != 0 && obj != 0 {
            unsafe { SelectObject(hdc, obj) }
        } else {
            0
        };
        Self {
            hdc,
            prev,
            _marker: PhantomData,
        }
    }
}

impl Drop for SelectedGdiObj<'_> {
    fn drop(&mut self) {
        if self.hdc != 0 && self.prev != 0 && self.prev != -1 {
            // SAFETY: Restores the previous GDI object before the temporary object is deleted.
            unsafe {
                SelectObject(self.hdc, self.prev);
            }
            self.prev = 0;
        }
    }
}

pub struct ClipboardLock {
    _private: (),
}

impl ClipboardLock {
    pub fn open(owner: HWND) -> Option<Self> {
        // SAFETY: `OpenClipboard` accepts 0 or a valid window handle; non-zero return grants clipboard ownership until `CloseClipboard`.
        if unsafe { OpenClipboard(owner) } != 0 {
            Some(Self { _private: () })
        } else {
            None
        }
    }
}

impl Drop for ClipboardLock {
    fn drop(&mut self) {
        // SAFETY: Matches the successful `OpenClipboard` in `ClipboardLock::open`.
        unsafe {
            CloseClipboard();
        }
    }
}

pub struct HookGuard {
    raw: AtomicIsize,
}

impl HookGuard {
    pub const fn new() -> Self {
        Self {
            raw: AtomicIsize::new(0),
        }
    }

    pub fn load(&self, ordering: Ordering) -> HHOOK {
        self.raw.load(ordering)
    }

    pub fn store(&self, hook: HHOOK) {
        let prev = self.raw.swap(hook, Ordering::SeqCst);
        if prev != 0 {
            // SAFETY: `prev` was an active `HHOOK` replaced by a newly installed handle.
            unsafe {
                UnhookWindowsHookEx(prev);
            }
        }
    }

    pub fn unhook(&self) {
        let prev = self.raw.swap(0, Ordering::SeqCst);
        if prev != 0 {
            // SAFETY: `prev` is a non-null `HHOOK` registered via `SetWindowsHookExW`.
            unsafe {
                UnhookWindowsHookEx(prev);
            }
        }
    }
}

impl Default for HookGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for HookGuard {
    fn drop(&mut self) {
        self.unhook();
    }
}

pub struct WinEventHookGuard {
    raw: AtomicIsize,
}

impl WinEventHookGuard {
    pub const fn new() -> Self {
        Self {
            raw: AtomicIsize::new(0),
        }
    }

    pub fn load(&self, ordering: Ordering) -> HWINEVENTHOOK {
        self.raw.load(ordering)
    }

    pub fn store(&self, hook: HWINEVENTHOOK) {
        let prev = self.raw.swap(hook, Ordering::SeqCst);
        if prev != 0 {
            // SAFETY: `prev` was an active `HWINEVENTHOOK` replaced by a newly installed handle.
            unsafe {
                UnhookWinEvent(prev);
            }
        }
    }

    pub fn unhook(&self) {
        let prev = self.raw.swap(0, Ordering::SeqCst);
        if prev != 0 {
            // SAFETY: `prev` is a valid `HWINEVENTHOOK` returned by `SetWinEventHook`.
            unsafe {
                UnhookWinEvent(prev);
            }
        }
    }
}

impl Default for WinEventHookGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for WinEventHookGuard {
    fn drop(&mut self) {
        self.unhook();
    }
}
