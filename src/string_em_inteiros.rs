use std::str::FromStr;
use std::io::{stdin, Read};

pub fn string_inteiros(){
    let mut um = "8";
    let mut dois = 11;
    let mut tres = String::from("");

    // dois = um.parse::<i32>().unwrap(); ->(essa funcionou bem)

    // // precisa ser impotado #use std::str::FromStr;

    // dois = i32::from_str(um).unwrap_or(0); ->(essa funcionou bem)
    // dois = i32::from_str(um).unwrap(); ->(funcionou bem)
    // dois = um.trim().parse().expect("retorna uma mensagem se nao for possivel conveter"); ->(essa funcionou bem)
    // dois = um.trim().parse().unwrap(); ->(essa funcionou bem)
    // dois = um.parse().unwrap(); ->(essa parece a melhor opção)
    // let mut num = um.parse().unwrap();  #nao funciona
    // let mut num = i32::from_str(um).unwrap(); #funcionou
    // let mut num = i32::from_str(um); # sem 'unwrap()' nao funciona

    println!("Digite um numero: ");
    stdin().read_line(&mut tres);
    // let mut num = i32::from_str(tres).unwrap(); #nao funcionou

}