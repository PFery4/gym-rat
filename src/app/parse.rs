use color_eyre::eyre;
use std::{fs, path::PathBuf};
// use toml::{self, Table};

use crate::{config, session::Session};

pub fn list_valid_session_files() -> eyre::Result<Vec<PathBuf>> {
    // list all the valid session files that are present under the data directory.
    let mut session_files = Vec::new();
    let data_dir = config::get_data_dir()?;

    for entry in fs::read_dir(data_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let file_path = entry.path();
            if let Some(ext) = file_path.extension() {
                if ext == "toml" {
                    let file_contents = fs::read_to_string(&file_path)?;
                    // let file_table = file_contents.parse::<Table>()?;
                    let file_doc = toml_edit::Document::<String>::parse(file_contents)?;
                    // if let Ok(_) = Session::try_from(&file_table) {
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
