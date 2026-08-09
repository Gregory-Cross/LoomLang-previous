fn main() {
    let _linker = Loom::compiler::linker::Linker::new();
    println!("{}", version_banner());
    println!("Use Loom::compiler::linker::Linker to compile files.");
}

fn version_banner() -> String {
    format!("Loom Compiler (Version {})", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displayed_version_comes_from_cargo_package_metadata() {
        assert_eq!(
            version_banner(),
            format!("Loom Compiler (Version {})", env!("CARGO_PKG_VERSION"))
        );
        assert_ne!(version_banner(), "Loom Compiler (Version 1.0)");
    }
}
