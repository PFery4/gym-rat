use std::{any::Any, fmt::Debug, path::PathBuf};

use color_eyre::eyre;

use crate::session::Session;

pub trait AsAny {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

pub trait ContainSession {
    fn get_session(&self) -> &Session;
    fn get_mut_session(&mut self) -> &mut Session;
    fn set_session(&mut self, session: Session);
}

pub trait HandleFile {
    fn try_save(&self) -> eyre::Result<()>;
    fn is_saved(&self) -> bool;
    fn file_path(&self) -> PathBuf;
}

pub trait BoxClonable {
    fn clone_boxed(&self) -> Box<dyn HandleSessionFile>;
}

pub trait HandleSessionFile: Debug + AsAny + BoxClonable + ContainSession + HandleFile {}
impl<T: Debug + AsAny + BoxClonable + ContainSession + HandleFile> HandleSessionFile for T {}
