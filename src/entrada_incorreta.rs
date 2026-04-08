use std::io::{stdout, stdin, Write};


pub fn tratando_erros(){
    let mut valor = String::new();

    print!("Digite um numero qualer: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut valor).expect("entrada");

    match valor.trim().parse::<u8>() {
        Ok(vlr) => print!("valor informado: {}", vlr),
        Err(..) => print!("nao entrou valor inteiro!")
    }

    print!("\n{}", valor + "teste")

}