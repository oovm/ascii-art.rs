use ascii_art::AsciiArt;
use clap::Parser;

fn main() {
    let cli = AsciiArt::parse();
    match cli.run() {
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
        Ok(..) => {}
    }
}
