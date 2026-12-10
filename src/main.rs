fn main() {
    let language = "Rust";
    let year = 2026;

    println!("Hello from {language} in {year}!");
}

#[cfg(test)]
mod tests {
    #[test]
    fn addition_works() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn string_contains_rust() {
        let message = "I am learning Rust";

        assert!(message.contains("Rust"));
    }
}
