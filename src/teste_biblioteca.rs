use std::io;

pub fn data(){
    // variáveis
    let mut day = String::new();
    let mut month = String::new();
    let mut year = String::new();

    // ler os dados a partir do prompt
    println!("Digite o seu dia de nascimento (apenas o dia, de 1 a 31):");
    io::stdin().read_line(&mut day).expect("Dia invalido");

    println!("Digite o seu mês de nascimento (apenas o mês, de 1 a 12):");
    io::stdin().read_line(&mut month).expect("Mes invalido");

    println!("Digite o seu ano de nascimento (apenas o ano, com quatro digitos, por exemplo 1977):");
    io::stdin().read_line(&mut year).expect("Ano invalido");
}