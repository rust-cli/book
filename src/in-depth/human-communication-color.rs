use anstyle::AnsiColor;

fn main() {
    let red = AnsiColor::Red.on_default();
    anstream::eprintln!("{red}error{red:#}: could not open config.toml");
}
