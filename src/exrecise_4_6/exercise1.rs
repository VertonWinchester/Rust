use std::io::{stdin, stdout, Write};


pub fn quadrados_calculados(){
    for i in 15..200 + 1 as u32 {
        println!("{}", i.pow(2))
    }

    // println!("\n\n");
    //
    // for i in 1..10 {
    //     let i = i as f64;
    //     println!("{}", i.sqrt())
    // }
}