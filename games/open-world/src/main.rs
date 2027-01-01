//! The program: it reads the command line and runs the rules and what the player sees of them.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use open_world::{Screen, assets, controls};
use open_world_rules::{OpenWorld, Time, saves};
use slime_app::AppConfig;
use slime_assets::CookedAssets;
use slime_platform::WindowConfig;
use slime_presentation::{WorldOptions, WorldPresentation};
use slime_world::SceneLibrary;

const USAGE: &str = "usage: open-world [--assets <directory>] [--save <file>] [--new] [--day] \
                     [--watch] [--frames <count>] [--lose-device-at <frame>]";

fn main() -> ExitCode {
    slime_app::init_diagnostics();
    let options = match parse_options(std::env::args_os().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // Held until the program returns, which says that it ended well.
    let _reports = slime_app::keep_crash_reports(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let found = || {
        let program = std::env::current_exe().ok()?;
        assets::default_directory(&program)
    };
    let cooked = match options.assets.or_else(found) {
        Some(directory) => CookedAssets::open(&directory).map_err(|error| error.to_string()),
        None => Err("there is no cooked data of the game".to_owned()),
    };
    let cooked = match cooked {
        Ok(cooked) => cooked,
        Err(why) => {
            eprintln!("{why}\n{}", assets::HOW_TO_COOK);
            return ExitCode::FAILURE;
        }
    };
    let scenes = SceneLibrary::of(cooked.clone());
    let mut rules = OpenWorld::new(scenes, saves::hold(options.save));
    if !options.new {
        rules = rules.resuming();
    }
    if options.day {
        rules = rules.starting_at(Time::Day);
    }
    if options.watch {
        rules = rules.watching(cooked.clone());
    }
    let shown = WorldOptions {
        watch: options.watch,
        frame_limit: options.frame_limit,
        lose_device_at: options.lose_device_at,
        how_to_cook: assets::HOW_TO_COOK.to_owned(),
    };
    let screen = Screen::new();
    #[cfg(feature = "development")]
    let screen = slime_devui::WithPanels::new(screen);
    let mut presentation = WorldPresentation::new(cooked, shown, screen);
    let config = AppConfig {
        window: Some(WindowConfig {
            title: "Open world".to_owned(),
            ..WindowConfig::default()
        }),
        controls: controls::table(),
        ..AppConfig::default()
    };
    match slime_app::run(&mut rules, &mut presentation, &config) {
        Ok(()) => ExitCode::SUCCESS,
        // `run` has logged the error with its causes.
        Err(_) => ExitCode::FAILURE,
    }
}

/// The command line's options, as `README.md` says them.
#[derive(Debug, Default, PartialEq)]
struct Options {
    assets: Option<PathBuf>,
    save: Option<PathBuf>,
    new: bool,
    day: bool,
    watch: bool,
    frame_limit: Option<u64>,
    lose_device_at: Option<u64>,
}

/// The options that `arguments`, the command line without the program's name, give.
fn parse_options(arguments: impl IntoIterator<Item = OsString>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        let name = argument.to_str().unwrap_or_default();
        let mut value = || arguments.next().ok_or(format!("{name} needs a value"));
        let count = |value: OsString| {
            let count = value.to_str().and_then(|value| value.parse().ok());
            count.ok_or(format!("invalid frame count `{}`", value.display()))
        };
        match name {
            "--new" => options.new = true,
            "--day" => options.day = true,
            "--watch" => options.watch = true,
            "--assets" => options.assets = Some(value()?.into()),
            "--save" => options.save = Some(value()?.into()),
            "--frames" => options.frame_limit = Some(count(value()?)?),
            "--lose-device-at" => options.lose_device_at = Some(count(value()?)?),
            _ => return Err(format!("unknown argument `{}`", argument.display())),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_says_the_run_its_file_and_its_end() {
        let parse = |line: &str| parse_options(line.split_whitespace().map(OsString::from));
        assert_eq!(parse(""), Ok(Options::default()));
        let line = "--new --day --watch --save run.toml --assets cooked --frames 2 \
                    --lose-device-at 1";
        let all = Options {
            assets: Some("cooked".into()),
            save: Some("run.toml".into()),
            new: true,
            day: true,
            watch: true,
            frame_limit: Some(2),
            lose_device_at: Some(1),
        };
        assert_eq!(parse(line), Ok(all));
        for wrong in ["--save", "--frames", "--frames soon", "--night"] {
            assert!(parse(wrong).is_err(), "{wrong}");
        }
    }
}
