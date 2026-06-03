use color_eyre::eyre;
use tokio::time::Duration;
use toml;

pub mod parse;

#[derive(Debug)]
pub struct Set {
    name: String,
    duration: Duration,
}

impl TryFrom<toml::Table> for Set {
    type Error = eyre::Report;

    fn try_from(value: toml::Table) -> Result<Self, Self::Error> {
        if value.len() != 1 {
            return Err(eyre::eyre!(
                "Table containing Set information should have 1 and only 1 entry: {value:?}"
            ));
        } else {
            let (name, duration) = value.iter().next().expect("Table has 1 and only 1 entry.");
            let duration = Duration::from_secs(
                duration
                    .as_integer()
                    .ok_or(eyre::eyre!("Table value is not an integer: {value:?}"))?
                    as u64,
            );

            Ok(Self::new(name, duration))
        }
    }
}

impl Set {
    pub fn new(name: &str, duration: Duration) -> Self {
        Self {
            name: name.to_string(),
            duration,
        }
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_duration(&self) -> &Duration {
        &self.duration
    }
}

fn recursively_process_sets_array(mut arr: toml::value::Array) -> eyre::Result<toml::value::Array> {
    let mut out_arr = toml::value::Array::new();

    let repeat: i64;
    if let toml::Value::Integer(x) = arr[0] {
        repeat = x;
        arr.remove(0);
    } else {
        repeat = 1;
    }

    for _ in 0..repeat {
        for elem in &arr {
            match elem {
                toml::Value::Array(_) => {
                    let elem = elem.as_array().unwrap().clone();
                    out_arr.extend(recursively_process_sets_array(elem)?);
                }
                toml::Value::Table(_) => {
                    out_arr.push(elem.clone());
                }
                _ => {
                    return Err(eyre::eyre!(
                        "Incorrect Array structure: arrays in session strings should \
                        only contain Tables and/or nested Arrays."
                    ));
                }
            }
        }
    }

    Ok(out_arr)
}

pub fn get_sets(value: &mut toml::Table) -> eyre::Result<Vec<Set>> {
    let mut sets = Vec::new();

    let Some(toml::Value::Table(mut contents_table)) = value.remove("session") else {
        return Err(eyre::eyre!(
            "Incorrect file structure: the session `toml` file should \
            contain a Table named `session` at the root.\n\n{value:?}"
        ));
    };

    let Some(toml::Value::Array(mut arr)) = contents_table.remove("sets") else {
        return Err(eyre::eyre!(
            "Incorrect file structure: the `session` Table stored within the `toml` file should \
            contain an Array named `sets`.\n\n{contents_table:?}"
        ));
    };

    arr = recursively_process_sets_array(arr)?;

    for elem in arr {
        let elem = elem.as_table().ok_or(eyre::eyre!(
            "all the elements in arr should be of type Table."
        ))?;
        sets.push(Set::try_from(elem.clone())?);
    }

    Ok(sets)
}

#[derive(Debug)]
pub struct Session {
    sets: Vec<Set>,
    elapsed_duration: Duration,
}

impl TryFrom<&mut toml::Table> for Session {
    type Error = eyre::Report;

    fn try_from(value: &mut toml::Table) -> Result<Self, Self::Error> {
        let sets = get_sets(value)?;
        Ok(Session::new(sets))
    }
}

impl Session {
    pub fn new(sets: Vec<Set>) -> Self {
        Self {
            sets,
            elapsed_duration: Duration::ZERO,
        }
    }

    pub fn get_sets(&self) -> &Vec<Set> {
        &self.sets
    }

    pub fn get_set(&self, idx: usize) -> Option<&Set> {
        self.sets.get(idx)
    }

    pub fn get_elapsed_duration(&self) -> &Duration {
        &self.elapsed_duration
    }

    pub fn get_total_duration(&self) -> Duration {
        self.sets.iter().map(|set| set.duration).sum()
    }

    pub fn get_total_amount_of_sets(&self) -> usize {
        self.sets.len()
    }

    fn get_cumulative_set_durations_iterator(&self) -> impl Iterator<Item = Duration> {
        self.sets.iter().scan(Duration::ZERO, |cumsum, set| {
            *cumsum += set.duration;
            Some(*cumsum)
        })
    }

    fn get_set_index(&self, d: Duration) -> Option<usize> {
        self.get_cumulative_set_durations_iterator()
            .position(|x| x > d)
    }

    pub fn get_active_set_index(&self) -> Option<usize> {
        self.get_set_index(self.elapsed_duration)
    }

    pub fn get_remaining_duration_until_next_set(&self) -> Option<Duration> {
        Some(
            self.get_cumulative_set_durations_iterator()
                .nth(self.get_active_set_index()?)?
                .saturating_sub(self.elapsed_duration),
        )
    }

    pub fn get_active_set_name(&self) -> Option<&str> {
        Some(&self.sets[self.get_active_set_index()?].name)
    }

    pub fn update(&mut self, duration: Duration) -> bool {
        // returns a bool, which specifies whether the duration update causes the session
        // to have a new active set.

        let is_moving_to_a_new_set = self.get_set_index(duration) != self.get_active_set_index();
        self.elapsed_duration = duration;

        is_moving_to_a_new_set
    }
}
