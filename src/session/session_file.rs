use crate::config;
use color_eyre::eyre::{self, OptionExt};
use std::path::{Path, PathBuf};

pub fn get_file_name(file_path: &Path) -> eyre::Result<String> {
    Ok(file_path
        .file_prefix()
        .ok_or_eyre("No file name")?
        .to_owned()
        .into_string()
        .map_err(|e| eyre::eyre!(format!("File name contains invalid Unicode data: {:?}", e)))?)
}

pub fn get_file_path(file_name: &str) -> eyre::Result<PathBuf> {
    Ok(config::get_data_dir()?
        .join(file_name)
        .with_extension("toml"))
}
