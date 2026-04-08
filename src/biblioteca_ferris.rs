use ferris_says::say;
use std::io::{stdout, BufWriter};

pub fn teste_ferris() {
    let stdout = stdout();
    let message = String::from("Olá companheiros Rustáceos!");
    let width = message.chars().count();

    let mut writer = BufWriter::new(stdout.lock());
    say(message.as_bytes(), width, &mut writer).unwrap();
}