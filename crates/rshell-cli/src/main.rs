extern crate core;

use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};
use rshell_core::app::App;
use std::{path::PathBuf, process::exit};

#[derive(Parser, Debug)]
#[command(
    display_name = "RShell",
    bin_name = "rshell",
    version,
    disable_help_flag = true,
    disable_help_subcommand = true,
    disable_version_flag = true
)]
struct CliArgs {
    /// Display help
    #[arg(short, long, global = true)]
    help: bool,
    /// Display version
    #[arg(short, long, global = true)]
    version: bool,

    #[command(subcommand)]
    command: Option<Command>
}

#[derive(Subcommand, Debug)]
enum Command {
    #[command(flatten)]
    ConfigFile(ConfigFileCommand)
}

#[derive(Subcommand, Debug)]
enum ConfigFileCommand {
    Run {
        #[command(flatten)]
        args: ConfigFileArgs
    }
}

static DEFAULT_CONFIG_PATH: &str = env!("RSHELL_DEFAULT_CONFIG_PATH");

#[derive(Args, Debug)]
#[command(
    disable_help_flag = true,
    disable_help_subcommand = true,
    disable_version_flag = true
)]
struct ConfigFileArgs {
    /// Override default config path
    #[arg(short, long, default_value = DEFAULT_CONFIG_PATH)]
    config_path: PathBuf
}

fn main() {
    let mut cmd = CliArgs::command();
    let matches = cmd.clone().get_matches();
    let args = CliArgs::from_arg_matches(&matches).unwrap();

    if args.help {
        get_current_cmd(&mut cmd, &matches).print_help().unwrap();
        exit(0);
    }
    if args.version {
        println!("{}", CliArgs::command().render_long_version());
        exit(0);
    }

    let Some(subcommand) = args.command else {
        CliArgs::command().print_help().unwrap();
        exit(0);
    };

    match subcommand {
        Command::ConfigFile(ConfigFileCommand::Run { args }) => {
            let app = App::new().unwrap();
            app.run(args.config_path).unwrap();
        }
    }
}

fn get_current_cmd<'a>(
    mut cmd: &'a mut clap::Command,
    matches: &clap::ArgMatches
) -> &'a mut clap::Command {
    let mut current_matches = matches;

    while let Some((sub_name, sub_matches)) = current_matches.subcommand() {
        if cmd.find_subcommand(sub_name).is_some() {
            cmd = cmd.find_subcommand_mut(sub_name).unwrap();
            current_matches = sub_matches;
        } else {
            break;
        }
    }

    cmd
}
