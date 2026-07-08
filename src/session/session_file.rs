use crate::config;
use std::path::{Path, PathBuf};

pub fn get_file_name(file_path: &Path) -> String {
    file_path
        .file_prefix()
        .expect("todo: figure out whether this should be handled better.")
        .to_owned()
        .into_string()
        .expect("todo: figure out whether this should be handled better.")
}

pub fn get_file_path(file_name: &str) -> PathBuf {
    let mut file_path =
        config::get_data_dir().expect("todo: figure out a better way to handle this");
    file_path.push(file_name);
    file_path.set_extension("toml");
    file_path
}
