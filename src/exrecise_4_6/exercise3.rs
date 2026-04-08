


pub fn somar_pares_1_500(){
    let mut x:u32 = 0;
    for i in 1..501 {
        if i % 2 == 0 { x += i }
    }
    println!("total = {}", x)
}