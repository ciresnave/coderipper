fn port(text: &str) -> Result<u16, String> {
    text.parse::<u16>().map_err(|_| "bad port".to_string())
}

fn main() {
    println!("{:?}", port("80"));
}
