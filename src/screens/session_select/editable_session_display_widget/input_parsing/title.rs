use color_eyre::eyre::{self, Ok};

#[derive(Debug, Default, PartialEq)]
pub struct SessionTitle(String);

impl SessionTitle {
    pub fn get_value(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for SessionTitle {
    type Error = eyre::Report;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // TODO: perform validation of the Session Title

        Ok(Self(value.to_string()))
    }
}
