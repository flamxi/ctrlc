// ctrlc

use clap::Parser;
use copypasta::{ClipboardContext, ClipboardProvider};
use tokio::io::AsyncReadExt;

#[derive(Parser, Debug)]
#[command(version, about)]
struct CopyMachine {
    #[arg(short, long)]
    // input file to copy its content
    file: Option<String>,

    #[arg(short, long, default_value_t = 0)]
    // how many lines to copy, 0 -> all of them
    lines: usize,

    #[arg(short, long, default_value_t = false)]
    // verbose output
    verbose: bool,
}

impl CopyMachine {
    pub async fn copy(self) {
        let mut buffer = String::new();
        let mut clipboard = ClipboardContext::new().expect("couldn't get clipboard context");

        match self.file {
            Some(path) => {
                let mut file = tokio::fs::File::open(path)
                    .await
                    .expect("couldn't read file");
                file.read_to_string(&mut buffer)
                    .await
                    .expect("couldn't read file content");
            }
            None => {
                let mut stdin = tokio::io::stdin();
                stdin
                    .read_to_string(&mut buffer)
                    .await
                    .expect("couldn't read stdin");
            }
        }

        if self.lines != 0 {
            buffer = buffer
                .lines()
                .take(self.lines)
                .collect::<Vec<&str>>()
                .join("\n");
        }

        let lines = buffer.lines().count();
        let bytes = buffer.len();
        clipboard.set_contents(buffer).expect("couldn't copy data");
        let _ = clipboard
            .get_contents()
            .expect("couldn't confirm data was copied");

        if self.verbose {
            println!("copied {} lines, {} bytes", lines, bytes)
        }
    }
}

#[tokio::main]
async fn main() {
    let machine = CopyMachine::parse();
    machine.copy().await;
}
