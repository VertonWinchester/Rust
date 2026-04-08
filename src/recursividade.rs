use std::io::{stdin, stdout, Write};


fn recursiva(n1:u64)-> u64{
    return if n1 == 0 { 1 }
    else { n1 * recursiva( n1 - 1) }
}

pub fn inicio(){
    let mut n2 = String::new();
    print!("Digit o factorial que deja verifier: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut n2).expect("valor invalido");
    let n2: u64 = match n2.trim().parse() {
        Ok(valor)=> valor,
        Err(_)=> 0
    };
    println!("{:2}", recursiva(n2));

}