pub fn valores(){
    let mut nome = "Everton";
    let mut idade = 32;
    let mut peso = 65.55;
    let mut sexo_masculino = true;

    println!("{} tem {} anos, {} Kg do sexo masculino? {}",
             nome, idade, peso, sexo_masculino);

    nome = "juquina";
    idade = 12;
    peso = 70.32;
    sexo_masculino = false;


    println!("{} tem {} anos, {} Kg do sexo masculino? {}",
             nome, idade, peso, sexo_masculino);
}