# gym-rat

A simple and configurable high-intensity interval training (HIIT) timer, available from within the comfort of your own terminal!

`gym-rat` is a terminal user interface built in [Rust](https://rust-lang.org/), using the [ratatui](https://ratatui.rs) library.


# Installation

For now, the only option is to build from source.

## From source

Building from source requires `rustc` and `cargo` to be installed.
From within the repository's root directory, run:
```
$ cargo build --release
```

The `gym-rat` executable can then be found under `target/release`. You can move it to some directory that is within your `$PATH`.

# Usage

run the program with the following command:
```
$ gym-rat
```

The program will start, with the session selection screen visible.

## Session Selection Screen

The session selection screen is where you can see and manage your sessions.
A HIIT schedule is called a session, and this screen provides an interface to create, inspect and modify them.

The screen is composed of two separate panels. The session selection panel, on the left, and the session edit panel, on the right (only visible when a session is selected).

### 1. Session Selection Panel:

This panel is composed of a list of existing user-created sessions, and a default session at the bottom of the list.

| Command | Action|
| --- | --- |
| <kbd>K</kbd> \| <kbd>↑</kbd> | Move up in the list of sessions. |
| <kbd>J</kbd> \| <kbd>↓</kbd> | Move down in the list of sessions. |
| <kbd>H</kbd> \| <kbd>←</kbd> | Select no session. |
| <kbd>L</kbd> \| <kbd>→</kbd> | Enter the session edit panel to begin editing the currently selected session (create a new session if no session is currently selected). |
| <kbd>D</kbd> \| <kbd>Backspace</kbd> \| <kbd>Delete</kbd> | Delete the selected session (press the key again to confirm your decision). |
| <kbd>Space</kbd> \| <kbd>Enter</kbd> | Start the HIIT timer with the selected session. |
| <kbd>Q</kbd> \| <kbd>Esc</kbd> | Quit the program. |

### 2. Session Edit Panel:

| Command | Action|
| --- | --- |
| <kbd>K</kbd> \| <kbd>↑</kbd> | Move up across the editable session entries. |
| <kbd>J</kbd> \| <kbd>↓</kbd> | Move down across the editable session entries. |
| <kbd>Tab</kbd> | Toggle selection between name / duration fields (for editing the start set, end set, or the set in between active sets). |
| <kbd>H</kbd> \| <kbd>←</kbd> | Switch from selecting the duration field to the name field (if the duration field was selected), or return to the session selection screen (if the name field was selected). |
| <kbd>L</kbd> \| <kbd>→</kbd> | Switch from selecting the name field to the duration field (if the name field was selected). |
| <kbd>I</kbd> \| <kbd>Space</kbd> \| <kbd>Enter</kbd> | Begin editing the selected entry (type your desired value for the entry, confirm with <kbd>Enter</kbd> or cancel with <kbd>Esc</kbd>). |
| <kbd>A</kbd> \| <kbd>N</kbd> | Add a new set to the list of sets (*after* the currently selected set) |
| <kbd>Ctrl</kbd> + <kbd>A</kbd> \| <kbd>Ctrl</kbd> + <kbd>N</kbd> | Add a new set to the list of sets (*before* the currently selected set) |
| <kbd>D</kbd> \| <kbd>Backspace</kbd> \| <kbd>Delete</kbd> | Delete the currently selected set (if a set is selected), or erase the title of the session (if the title is selected). |
| <kbd>w</kbd> \| <kbd>Ctrl</kbd> + <kbd>S</kbd> | Save the session. |
| <kbd>Q</kbd> \| <kbd>Esc</kbd> | Return to the session selection panel. |

## Timer Screen

The timer screen is where you can play one of the sessions you created, and follow a HIIT workout routine.

The screen shows a timer that indicates the time left until the next set, as well as additional information to help keep track of how many sets and how much time are left until the end of the session.

| Command | Action|
| --- | --- |
| <kbd>P</kbd> \| <kbd>Space</kbd> | Start / Stop the timer. |
| <kbd>H</kbd> \| <kbd>←</kbd> | Roll back by a set amount of seconds. |
| <kbd>L</kbd> \| <kbd>→</kbd> | Fast-forward by a set amount of seconds. |
| <kbd>R</kbd> | Reset the timer back to its initial state. |
| <kbd>Q</kbd> \| <kbd>Esc</kbd> | Return to the session selection screen. |

# Configuration

## Using different directories for configuration and program data

The program uses two directories:
- a config directory (`$HOME/.config/gym-rat` by default), for configuration of the program and of the default session.
- a data directory (`$HOME/.local/share/gym-rat` by default), for storing user-created session files.

if you want to set another location for any/both of these directories, you can do so by providing the desired paths inside the following environment variables:
- `GYM_RAT_CONFIG_DIR`
- `GYM_RAT_DATA_DIR`

## Configuring the application

`gym-rat` can be configured by editing the `config.toml` configuration file, which can be found in the config directory.
Comments inside the config file provide explanations for each possible configuration.

## Theme

In order to apply a color theme, the themes directory must first be created.
It is a subdirectory of the config directory:

```
$ # from within gym-rat's config directory
$ mkdir -p themes
```

You can keep a collection of color themes inside this directory.
Themes are simple `.toml` config files, with the following structure:

```
# custom_theme.toml
text = "#<hexcode>"             # color of text elements
border = "#<hexcode>"           # color of UI borders
header = "#<hexcode>"           # color of UI section headers
prefix = "#<hexcode>"           # color of markers
clock = "#<hexcode>"            # color of clock digits
background = "#<hexcode>"       # background color (optional)
```

Every value in a theme config file must be a valid hex color code.
You may omit key/value pairs, in which case the corresponding UI element will be colored in plain white (omitting the background will set no background color).
Example theme config files can be found inside [`/data/themes/`](/data/themes/).

A color theme can be applied by specifying a `theme` entry at the root of the `config.toml` file:

```
# config.toml
theme = "custom_theme"
```

If you do so, `gym-rat` will look inside the `themes` subdirectory for the config file named `custom_theme.toml`, and apply it.

# Uninstallation

Delete the `gym-rat` executable.
Additionally, you can remove the config and data directories.
