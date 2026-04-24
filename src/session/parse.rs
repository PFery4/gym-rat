use color_eyre::eyre;
use std::{fs, path::PathBuf};
use toml::{self, Table, Value, value::Array};

use crate::{
    config,
    session::{Session, Set},
};

fn recursively_process_sets_array(mut arr: Array) -> eyre::Result<Array> {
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

pub fn parse_schedule(schedule_str: &str) -> eyre::Result<Session> {
    let mut file_table = schedule_str.parse::<Table>()?;
    let mut sets = Vec::new();

    let Some(Value::Table(mut contents_table)) = file_table.remove("schedule") else {
        return Err(eyre::eyre!(
            "Incorrect schedule structure: the schedule `toml` file should \
            contain a Table named `schedule` at the root."
        ));
    };

    let Some(Value::Array(mut arr)) = contents_table.remove("sets") else {
        return Err(eyre::eyre!(
            "Incorrect schedule structure: the 'schedule' Table stored within the `toml` file should \
            contain an Array named `sets`."
        ));
    };

    arr = recursively_process_sets_array(arr)?;

    for elem in arr {
        let elem = elem.as_table().ok_or(eyre::eyre!(
            "all the elements in arr should be of type Table."
        ))?;
        sets.push(Set::try_from(elem.clone())?);
    }

    Ok(Session::new(sets))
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
                    if let Ok(_) = parse_schedule(&file_contents) {
                        schedule_files.push(file_path);
                    };
                }
            }
        }
    }

    schedule_files.sort();
    Ok(schedule_files)
}
