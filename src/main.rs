use std::process::ExitCode;

use ccs::{
    cli::{Cli, Command, CompletionShell},
    completion, interactive, store,
    writer::{self, OverwriteMode},
};
use clap::Parser;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::from(1)
        }
    }
}

fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let current_dir = std::env::current_dir()?;

    match cli.command {
        Some(Command::List) => {
            for profile in store::list_profiles()? {
                println!("{profile}");
            }
        }
        Some(Command::Current) => {
            print!("{}", writer::read_local_settings(&current_dir)?);
        }
        Some(Command::Init) => {
            store::init_examples(cli.force)?;
        }
        Some(Command::Raw) => {
            let profile = interactive::prompt_full_profile()?;
            let overwrite_mode = if cli.force {
                OverwriteMode::Force
            } else {
                OverwriteMode::Deny
            };
            writer::write_local_settings(&current_dir, &profile, overwrite_mode)?;
        }
        Some(Command::Np) => {
            let new_provider = interactive::prompt_new_provider()?;
            let mut index = store::load_index()?.unwrap_or(ccs::schema::IndexConfig {
                base_urls: Vec::new(),
            });
            store::insert_provider(&mut index, new_provider.provider)?;
            store::save_index(&index)?;
            if let Some((profile_name, profile)) = new_provider.profile {
                store::save_profile(&profile_name, &profile, cli.force)?;
            }
        }
        Some(Command::Completion { shell }) => {
            let shell = match shell {
                CompletionShell::Bash => clap_complete::Shell::Bash,
                CompletionShell::Fish => clap_complete::Shell::Fish,
                CompletionShell::Zsh => clap_complete::Shell::Zsh,
            };
            completion::print(shell);
        }
        Some(Command::Profile(args)) => {
            let profile_name = args
                .first()
                .cloned()
                .unwrap_or_else(|| "missing-profile".to_string());
            let profile = store::load_profile(&profile_name)?;
            let overwrite_mode = if cli.force {
                OverwriteMode::Force
            } else {
                OverwriteMode::Deny
            };
            writer::write_local_settings(&current_dir, &profile, overwrite_mode)?;
        }
        None => {
            let profile = interactive::build_from_index_or_prompt()?;
            let overwrite_mode = if cli.force {
                OverwriteMode::Force
            } else {
                OverwriteMode::Deny
            };
            writer::write_local_settings(&current_dir, &profile, overwrite_mode)?;
        }
    }
    Ok(())
}
