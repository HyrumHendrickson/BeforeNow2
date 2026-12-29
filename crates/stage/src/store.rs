//! A little text kept from one day to the next: files beside the levels, or
//! the browser's own storage when the game is a web page.

#[cfg(not(target_arch = "wasm32"))]
mod place {
    use crate::levels_dir;
    use std::path::PathBuf;

    /// Beside the levels folder or, if there is none, beside the program.
    fn path(name: &str) -> Option<PathBuf> {
        let beside = || std::env::current_exe().ok().map(|p| p.with_file_name(name));
        levels_dir().map(|d| d.with_file_name(name)).or_else(beside)
    }

    pub fn read(name: &str) -> Option<String> {
        std::fs::read_to_string(path(name)?).ok()
    }

    /// Written aside first, so that a crash cannot leave half a file.
    pub fn write(name: &str, text: &str) -> Result<(), String> {
        let path = path(name).ok_or("there is nowhere to write")?;
        let aside = path.with_extension("part");
        std::fs::write(&aside, text)
            .and_then(|()| std::fs::rename(&aside, &path))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn remove(name: &str) -> Result<(), String> {
        let path = path(name).ok_or("there is nowhere to look")?;
        std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// The other half of this is in `web/shell.html`.
#[cfg(target_arch = "wasm32")]
mod place {
    #[link(wasm_import_module = "env")]
    extern "C" {
        fn store_size(key: *const u8, len: usize) -> i32;
        fn store_read(key: *const u8, len: usize, into: *mut u8);
        fn store_write(key: *const u8, len: usize, text: *const u8, size: usize) -> i32;
        fn store_remove(key: *const u8, len: usize);
    }

    /// The loader looks for this, to see that both halves belong together.
    #[no_mangle]
    extern "C" fn store_crate_version() -> u32 {
        1
    }

    pub fn read(name: &str) -> Option<String> {
        // SAFETY: the page reads `name` where told, and fills exactly the
        // number of bytes that it has just given as the size.
        let bytes = unsafe {
            let size = usize::try_from(store_size(name.as_ptr(), name.len())).ok()?;
            let mut bytes = vec![0; size];
            store_read(name.as_ptr(), name.len(), bytes.as_mut_ptr());
            bytes
        };
        String::from_utf8(bytes).ok()
    }

    pub fn write(name: &str, text: &str) -> Result<(), String> {
        // SAFETY: the page only reads the two strings, during the call.
        let kept = unsafe { store_write(name.as_ptr(), name.len(), text.as_ptr(), text.len()) };
        (kept == 1).then_some(()).ok_or_else(|| "the browser does not allow it on this page".into())
    }

    pub fn remove(name: &str) -> Result<(), String> {
        // SAFETY: the page only reads the name, during the call.
        unsafe { store_remove(name.as_ptr(), name.len()) };
        Ok(())
    }
}

pub use place::{read, remove, write};
