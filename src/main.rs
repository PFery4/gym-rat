use crate::{app::App, session::set::Set};

pub mod app;
pub mod config;
pub mod event;
pub mod screens;
pub mod session;
pub mod sounds;
pub mod timer;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    // use crate::session::{self, set, setblock};
    // use tokio::time::Duration;
    // use toml_edit;
    // use toml;

    // let start_set = set::Set::new("Little Start!", Duration::from_secs(4));
    // // let set_toml_table = toml::Table::from(&start_set);
    // let set_toml_edit_table = toml_edit::Table::from(&start_set);
    // // dbg!(set_toml_table);
    // // dbg!(set_toml_edit_table);

    // let setblock = setblock::SetBlock::new(
    // vec![
    //     set::Set::new("coucou", Duration::from_secs(20)),
    //     set::Set::new("hello", Duration::from_secs(25))
    //     ],
    //     3,
    //     Some(Set::new("pause", Duration::from_secs(10)))
    // );
    // // let set_block_toml_table = toml::Table::from(&setblock);
    // let set_block_toml_edit_table = toml_edit::Table::from(&setblock);
    // // dbg!(set_block_toml_table);
    // // dbg!(set_block_toml_edit_table);

    // let session = session::Session::new(
    //     setblock,
    //     Some(start_set),
    //     Some(set::Set::new("End SET!", Duration::from_secs(60)))
    // );
    // // let session_toml_table = toml::Table::from(&session);
    // let session_toml_edit_table = toml_edit::Table::from(&session);
    // // dbg!(session_toml_table);
    // // dbg!(session_toml_edit_table);

    // // let session_toml_str = session_toml_table.to_string();
    // let session_toml_edit_doc = toml_edit::DocumentMut::from(session_toml_edit_table);

    // // println!("toml:\n\n----------------------------------------");
    // // println!("{}", session_toml_table);
    // // println!("----------------------------------------");
    // println!("toml_edit:\n\n----------------------------------------");
    // println!("{}", session_toml_edit_doc.to_string());
    // println!("----------------------------------------");

    // Ok(())

    config::mkdir_project_config_directory()?;
    color_eyre::install()?;
    let terminal = ratatui::init();
    let result = App::new()?.run(terminal).await;
    ratatui::restore();
    result
}
