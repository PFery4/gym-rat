use color_eyre::eyre;
use std::{fs, path::PathBuf};
use toml::{self, Table, Value, value::Array};

use crate::{
    config,
    session::Session,
};

pub fn recursively_process_sets_array(mut arr: Array) -> eyre::Result<Array> {
    let mut out_arr = Array::new();

    let repeat: i64;
    if let Value::Integer(x) = arr[0] {
        repeat = x;
        arr.remove(0);
    } else {
        repeat = 1;
    }

    for _ in 0..repeat {
        for elem in &arr {
            match elem {
                Value::Array(_) => {
                    let elem = elem.as_array().unwrap().clone();
                    out_arr.extend(recursively_process_sets_array(elem)?);
                }
                Value::Table(_) => {
                    out_arr.push(elem.clone());
                }
                _ => {
                    return Err(eyre::eyre!(
                        "Incorrect Array structure: arrays in schedule strings should \
                        only contain Tables and/or nested Arrays."
                    ));
                }
            }
        }
    }

    Ok(out_arr)
}

pub fn list_valid_schedule_files() -> eyre::Result<Vec<PathBuf>> {
    // list all the valid schedule files that are present under the data directory.
    let mut schedule_files = Vec::new();
    let data_dir = config::get_data_dir()?;

    for entry in fs::read_dir(data_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            let file_path = entry.path();
            if let Some(ext) = file_path.extension() {
                if ext == "toml" {
                    let file_contents = fs::read_to_string(&file_path)?;
                    let mut file_table = file_contents.parse::<Table>()?;
                    if let Ok(_) = Session::try_from(&mut file_table) {
                        schedule_files.push(file_path);
                    };
                }
            }
        }
    }

    schedule_files.sort();
    Ok(schedule_files)
}
