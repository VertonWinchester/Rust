use std::io;
use std::io::Write;

pub fn volume(){

    let mut comprimento = String::new();
    let mut largura = String::new();
    let mut altura = String::new();

    print!("Digit o comprimento: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut comprimento).expect("Valor invalid");
    print!("Digit a largura: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut largura).expect("Valor invalid");
    print!("Digit a altura: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut altura).expect("Valor invalid");

    let comprimento = comprimento.trim().parse::<u32>().expect("Impossible converts");
    let largura = largura.trim().parse::<u32>().expect("Impossible converts");
    let altura = altura.trim().parse::<u32>().expect("Impossible converts");

    let volume = comprimento * largura * altura;

    println!("Volume = {}", volume)

}
