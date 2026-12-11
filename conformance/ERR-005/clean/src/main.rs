fn port(text: &str) -> Result<u16, String> {
    text.parse::<u16>().map_err(|e| format!("bad port {text:?}: {e}"))
}

fn flag(text: &str) -> Result<bool, String> {
    // the only failure is "not true or false", which the message says
    text.parse::<bool>().map_err(|_| "expected true or false".to_string())
}

fn main() {
    let (tx, _rx) = std::sync::mpsc::channel::<u8>();
    println!("{:?} {:?}", port("80"), flag("true"));
    println!("{:?}", tx.send(1).map_err(|_| "receiver gone"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn drops_freely() {
        let _unused = "x".parse::<u8>().map_err(|_| ());
    }
}
