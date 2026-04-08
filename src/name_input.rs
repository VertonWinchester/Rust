pub  fn name(){
    let mut nome = String::new();
    // std::io::stdin().read_line(&mut nome); ->(se colocado aqui ficiona BAD)
    // let mut nome:String = "".to_string(); ->(funcionou bem)
    // let mut nome = "".to_string(); -> (funcionou sem inferencia)
    // let mut nome:String = new(); -> (nao funcionou bem)
    eprint!("Digite seu nome: ");
    std::io::stdin().read_line(&mut nome); // ->(apenas desta forma funcionou)
    print!("seu nome é {}",nome);
}