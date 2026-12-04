use std::{fs, path::Path};

use color_eyre::eyre::{self, OptionExt, eyre};
use sanitize_filename;
use stringcase;

#[derive(Clone, Debug, PartialEq)]
pub struct SessionTitle(String);

fn filename(value: &str) -> String {
    sanitize_filename::sanitize(stringcase::snake_case(value)) + ".toml"
}

impl SessionTitle {
    pub fn new_unique_in_directory(save_directory: &Path) -> Self {
        let mut title = String::from("New Session");
        let mut session_file_number = 1_usize;

        while save_directory.join(filename(&title)).exists() {
            title = format!("New Session ({})", session_file_number);
            session_file_number += 1;
        }

        Self::from(title.as_str())
    }

    pub fn get_title(&self) -> &str {
        &self.0
    }

    pub fn set_title(&mut self, title: &str) {
        self.0 = title.to_string();
    }

    pub fn get_filename(&self) -> String {
        filename(&self.0)
    }
}

impl From<&str> for SessionTitle {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl TryFrom<&Path> for SessionTitle {
    type Error = eyre::Report;

    fn try_from(value: &Path) -> Result<Self, Self::Error> {
        let file_name = value
            .file_name()
            .ok_or_eyre("file path terminates in `..`")?
            .to_str()
            .ok_or_eyre("file name contains invalid Unicode data")?;
        let file_contents = fs::read_to_string(value)?;

        let doc = toml_edit::Document::<String>::parse(file_contents)?;
        let title = doc
            .get("title")
            .ok_or_eyre("toml file does not have a `title` key")?
            .as_str()
            .ok_or_eyre("the `title` key inside the toml file is not a String")?;
        let expected_file_name = filename(title);

        match &expected_file_name == file_name {
            true => Ok(Self::from(title)),
            false => Err(eyre!(
                "`title` value inside the toml file does not match the toml file name"
            )),
        }
    }
}
