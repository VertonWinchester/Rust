use std::io::stdin;
use std::str::FromStr;

pub fn textos(){
    // let mut letras = String::new();
    // let mut caracteres = "10";
    // let mut letras2 = String::from("testando");
    // let mut letras3 = "outro teste".to_string();
    // println!("digite alguma coisa: ");
    // // std::io::stdin().read_line(&mut caracteres); -> erro nao aceita &str apenas String
    // stdin().read_line(&mut letras);
    // println!("digite alguma coisa: ");
    // // caracteres = stdin().read_line(&mut caracteres.to_string()).as_str; -> erro muita trincagem
    // println!("{} {}", letras, caracteres);
    // letras = caracteres.to_string();
    // caracteres = letras.as_str();
    // letras2.push_str(" concatenando! ");
    // // letras.push_str("testando"); #nao funciona com String::new()
    // println!("{} {}", letras, caracteres);
    // letras2.push_str(caracteres);
    // println!("{} {}", letras2, caracteres);

    /*
    nesse bloco veremos a contatenacao usando '+' nao funciona como
    tradicionalmente. Nesse caso  s1 deixa de ser valido.
    O operador'+' usa o metodo add.
    */
    let s1 = String::from("hello ");
    let s2 = String::from("word");
    let s3 = s1 + &s2; // nem adianta troca o simbolo
    println!("{}", s2);


    let s4 = String::from("tic");
    let s5 = String::from("tac");
    let s6 = String::from("toe");
    let s_teste = format!("{}-{}-{}", s4, s5, s6);
    println!("{}-{}-{}", s4, s5, s6); // nesse caso estamos fazendo um retorno de string -> funciona
    let s = s4 + "-" + &s5 + "-" + &s6;
    println!("{}", s);
    // println!("{}-{}-{}", s4, s5, s6 ); // tem que ser usado antes s recebe-los.
    println!("{}", s_teste)

}