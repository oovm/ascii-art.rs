use ascii_art::AsciiArt;

fn main() {
    if let Err(e) = AsciiArt::run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
