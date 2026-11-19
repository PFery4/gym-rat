use color_eyre::eyre;

use crate::session::Session;

pub trait SessionContainer {
    fn get_session(&self) -> &Session;
    fn get_mut_session(&mut self) -> &mut Session;
    fn set_session(&mut self, session: Session);
}

pub trait SessionFileWriter {
    fn try_save(&self) -> eyre::Result<()>;
    fn is_saved(&self) -> bool;
}
