use std::process::Command;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    let _ = Command::new("sh").arg("-c").arg(format!("ls {name}")).status();
}
