use toml::{self, Table, Value, value::Array};
use tokio::time::Duration;
use std::{env, error::Error, fs};

use crate::scheduler::{Scheduler, Set};

fn set_from_table_entry(table: Table) -> Result<Set, String> {
    if table.len() != 1 {
        return Err(format!(
            "Table containing Set information should have 1 and only 1 entry: \
            {:?}", &table
        ));
    } else {

        let (name, duration) = table.iter().next().unwrap();
        let duration = Duration::from_secs(duration.as_integer().unwrap() as u64);

        Ok(Set::new(&name, duration))
    }
}

fn recursively_process_sets_array(mut arr: Array) -> Result<Array, String> {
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
                },
                Value::Table(_) => {out_arr.push(elem.clone());},
                _ => {
                    return Err(
                        "Incorrect Array structure: arrays in schedule strings should \
                        only contain Tables and/or nested Arrays.".into()
                    );
                }
            }
        }
    }

    Ok(out_arr)
}

pub fn parse_schedule(schedule_str: &str) -> Result<Scheduler, Box<dyn Error>> {
    let mut toml_table = schedule_str.parse::<Table>()?;
    let mut sets = Vec::new();
    let Some(Value::Array(mut arr)) = toml_table.remove("sets") else {
        return Err(
            "Incorrect schedule structure: the schedule `toml` file should \
            contain a `sets` Array at the root.".into()
        )
    };

    let init_delay = match toml_table.remove("initial_delay") {
        Some(Value::Boolean(d)) => {d},
        None => {false},
        _ => {
            return Err(
                "Incorrect schedule structure: the schedule `toml` file should \
                either have an `initial_delay` boolean at the root, \
                or no `initial_delay` entry.".into()
            )
        },
    };

    arr = recursively_process_sets_array(arr)?;

    for elem in arr {
        let elem = elem.as_table().expect(
            "all the elements in arr should be of type Table."
        );
        sets.push(
            set_from_table_entry(elem.clone()).expect(
                "all tables within arr should have 1 single entry."
            )
        );
    }

    Ok(Scheduler::new(sets, init_delay))
}

pub fn parse_command_line_args() -> Scheduler {
    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    let contents = fs::read_to_string(file).unwrap();

    parse_schedule(&contents).unwrap()
}