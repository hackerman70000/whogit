use clap::Parser;

pub const BANNER: &str = r"
▄▄   ▄▄ ▄▄ ▄▄  ▄▄▄   ▄▄▄▄ ▄▄ ▄▄▄▄▄▄
██ ▄ ██ ██▄██ ██▀██ ██ ▄▄ ██   ██
 ▀█▀█▀  ██ ██ ▀███▀ ▀███▀ ██   ██
";

#[derive(Parser)]
#[command(name = "whogit")]
#[command(about = "Extract contributor emails from git commits")]
#[command(before_help = BANNER)]
pub struct Cli {
    #[arg(default_value = ".")]
    pub repo: String,

    #[arg(short, long, default_value = "text")]
    pub format: String,

    #[arg(long)]
    pub show_noreply: bool,
}
