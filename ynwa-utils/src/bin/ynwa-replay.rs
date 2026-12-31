use ynwa_utils::replay::{cli, project};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match cli::parse(&args) {
        Ok(cli) => cli,
        Err(message) => exit_with_error(&message),
    };

    if let Err(error) = project::run(&cli) {
        exit_with_error(&format!("failed to project replay: {}", error));
    }
}

fn exit_with_error(message: &str) -> ! {
    eprintln!("Error: {}", message);
    std::process::exit(1);
}
