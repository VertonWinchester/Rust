use rand::Rng;

pub fn mega_sorties(){
    for i in 1..7 {
        print!("{}{}", rand::thread_rng().gen_range(1,61), if i==6 {" <-" } else {"-"})
    }
    print!("mega-sena")
}