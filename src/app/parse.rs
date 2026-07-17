use color_eyre::eyre;
use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::session::Session;

pub fn list_valid_session_files(directory: &Path) -> eyre::Result<Vec<PathBuf>> {
    // list all the valid session files that are present under the provided directory.
    let mut session_files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let file_path = entry.path();
            if let Some(ext) = file_path.extension() {
                if ext == "toml" {
                    let file_contents = fs::read_to_string(&file_path)?;
                    let file_doc = toml_edit::Document::<String>::parse(file_contents)?;
                    if let Ok(_) = Session::try_from(file_doc.as_table()) {
                        session_files.push(file_path);
                    };
                }
            }
        }
    }

    session_files.sort();
    Ok(session_files)
}
