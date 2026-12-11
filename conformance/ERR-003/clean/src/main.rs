fn main() {
    let Some(name) = std::env::args().nth(1) else {
        eprintln!("usage: tool NAME");
        return;
    };
    println!("{name}");
}
