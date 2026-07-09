use crate::{config, screens::session_select::editable_session_display_widget::input_parsing::title::SessionTitle};
use color_eyre::eyre::{self, OptionExt};
use std::path::{Path, PathBuf};

pub fn get_file_title(file_path: &Path) -> eyre::Result<SessionTitle> {
    Ok(
        SessionTitle::try_from(
            file_path
                .file_prefix()
                .ok_or_eyre("No file name")?
                .to_str()
                .ok_or_eyre("File name contains invalid Unicode data")?
        )?
    )
}

pub fn get_file_path(file_name: &str) -> eyre::Result<PathBuf> {
    Ok(config::get_data_dir()?
        .join(file_name)
        .with_extension("toml"))
}
