use directories::{self, ProjectDirs};
use std::{fs, io, path::{Path, PathBuf}};


const PROJECT_QUALIFIER: &str = "";
const PROJECT_ORGANIZATION: &str = "";
const APPLICATION_NAME: &str = "hiit-tui-project";
const SCHEDULES_DIR_NAME: &str = "schedules";

pub mod defaults {
    pub mod event {
        /// The frequency at which tick events are emitted.
        pub const TICK_FPS: f64 = 30.0;
    }
    pub mod scheduler {
        pub const DEFAULT_SCHEDULE: &str = "
        sets = [
        {Warmup = 180},
        [
            8,
            {WORK = 20},
            {Rest = 10},
        ],
        {CoolDown = 180},
        ]
        ";
    }
    pub mod sounds {
        use tokio::time::Duration;

        pub const FREQUENCY: f32 = 800.;
        pub const AMPLIFICATION: f32 = 0.25;
        pub const DURATION: Duration = Duration::from_millis(750);
    }
    pub mod timer {
        use tokio::time::Duration;

        pub const FF_RB_DURATION: Duration = Duration::from_secs(3);
    }
}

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
    let Some(proj_dir) = project_dirs() else {
        panic!(
            "No valid home directory path could be retrieved from the operating system."
        )
    };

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
