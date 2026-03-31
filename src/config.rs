use directories::{self, ProjectDirs};
use std::{fs, io, path::{Path, PathBuf}};


const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";
const SCHEDULES_DIR_NAME: &str = "schedules";
pub const DEFAULT_SCHEDULE: &str = "
sets = [
  {Warmup = 180},
  [
    20,
    {WORK = 30},
    {Rest = 30},
  ],
  {CoolDown = 180},
]
";

pub fn project_dirs() -> Option<ProjectDirs> {
    ProjectDirs::from(&PROJECT_QUALIFIER, &PROJECT_ORGANIZATION, &APPLICATION_NAME)
}

pub fn schedules_dir() -> Option<PathBuf> {
    Some(project_dirs()?.config_dir().join(SCHEDULES_DIR_NAME))
}

pub fn create_dir_if_non_existent(path: &Path) -> io::Result<()> {
    if path.exists() {
        eprintln!("Directory exists already:\n{:?}", path.to_str()
            .expect("Path should be valid unicode."));
        Ok(())
    } else {
        eprintln!("Creating directory:\n{:?}", path.to_str());
        fs::create_dir(path)
    }
}

pub fn mkdir_project_config_directory() {

    if let Some(proj_dir) = project_dirs() {
        // create config base directory
        create_dir_if_non_existent(proj_dir.config_dir())
            .expect("config directory should exist.");
        // verifying the directory was properly created
        assert!(proj_dir.config_dir().exists());

        // create schedules subdirectory        
        create_dir_if_non_existent(&schedules_dir().unwrap())
            .expect("schedules subdirectory of the config directory should exist.");
        // verifying the directory was properly created
        assert!(schedules_dir().unwrap().exists());

    }

}
