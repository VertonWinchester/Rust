use std::io::{stdin, stdout, Write, Read};


fn factorial(n: u64)-> u64 {
    let mut f: u64 = 1;
    for i in 1..n + 1 {
        f *= i
    }
    return f;
}


pub fn comeco(){
    let mut x = String::new();
    print!("Digit factorial: ");
    stdout().flush().unwrap();
    stdin().read_line(&mut x).expect("valor invalid");

    let x: u64 = match x.trim().parse() {
        Ok(vlr)=> vlr,
        Err(..)=> 0
    };

    println!("valor: {}", factorial(x))

}