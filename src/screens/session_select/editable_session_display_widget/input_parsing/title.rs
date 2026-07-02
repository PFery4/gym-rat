use color_eyre::eyre::{self, Ok};

const DEFAULT_TITLE: &str = "";

pub struct SessionTitle(String);

impl SessionTitle {
    pub fn new(value: &str) -> eyre::Result<Self> {
        // TODO: perform validation of the Session Title

        Ok(Self(value.to_string()))
    }

    pub fn get_value(&self) -> &str {
        &self.0
    }
}

impl Default for SessionTitle {
    fn default() -> Self {
        Self(DEFAULT_TITLE.to_string())
    }
}
