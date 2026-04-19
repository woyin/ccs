use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "ccs")]
pub struct Cli {
    #[arg(long)]
    pub force: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    List,
    Current,
    Init,
    Raw,
    Np,
    Completion {
        shell: CompletionShell,
    },
    #[command(external_subcommand)]
    Profile(Vec<String>),
}

#[derive(Debug, Clone, ValueEnum)]
pub enum CompletionShell {
    Bash,
    Fish,
    Zsh,
}
