use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[arg(short, long, env = "CONFIG_PATH")]
    pub config: Option<String>,
}

pub fn parse() -> Cli {
    Cli::parse()
}
