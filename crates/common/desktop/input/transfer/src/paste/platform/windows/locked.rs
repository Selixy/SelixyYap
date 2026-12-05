use windows_sys::Win32::{Foundation::HANDLE, System::Memory::GlobalUnlock};

pub(super) struct Locked<'clipboard> {
    pub(super) handle: HANDLE,
    pub(super) bytes: &'clipboard [u8],
}

impl Locked<'_> {
    pub(super) fn bytes(&self) -> &[u8] {
        self.bytes
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        unsafe { GlobalUnlock(self.handle) };
    }
}
