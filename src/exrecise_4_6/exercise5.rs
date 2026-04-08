


pub fn inteiros_div4_menor_200(){
    let mut x = 1;
    while x <= u32::MAX {
        if x % 4 == 0 && x < 200 {println!("{:2}", x) }
        if x > 200 { break }
        x+=1;
    }
}