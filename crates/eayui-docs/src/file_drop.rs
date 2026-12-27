//! Records files dropped onto or pasted into the docs portal so the `Dropzone` preview can list them.

use crate::DocsApp;
use eayui_core::DroppedFile;

/// How many dropped file names the `Dropzone` preview keeps on screen.
const MAX_LISTED: usize = 5;

impl DocsApp {
    /// Adds a file's name to the `Dropzone` preview, dropping the oldest past [`MAX_LISTED`].
    pub(crate) fn record_dropped_file(&mut self, file: &DroppedFile) {
        let names = &mut self.preview.dropped_files;
        names.push(file.name().to_owned());
        if names.len() > MAX_LISTED {
            names.remove(0);
        }
    }
}
