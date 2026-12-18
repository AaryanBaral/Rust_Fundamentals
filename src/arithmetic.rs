const Global:i32 = 3232;
pub fn use_arithmetic(){
    let x: i32 = 10;
    let y: i32 = 25;
    let z: f32 = x as f32/y as f32;
    println!("{}",z);
    println!("{}", addition(10, 20));
    variables();
    data_types();
}

pub fn addition(x: i32, y:i32)->i32{
    return (x+y);
}

pub fn variables(){
    let mut x:i32 = 12021;
    let y:i32 = 2000;
    const z:i32 = 2102;
    x+=y;
    println!("let mute is {} let is {} const {} global is {}", x, y, z, Global);

}

pub fn data_types(){
    /*  the i data type is for singed integers 
        i8 is for 8 bits signed ranging from -128 to 127
        i16 is for 16 bits signed ranging from -32786 to 32787
        i32 is for 32 bits signed ranging from approx ±2.1 billion
        i64 is for 64 bits signed ranging from approx ±9.2 quintillion
        i128 is for 128 bits signed which is very large in range.

        examples are: 
    */

    let Kelvin:f32 = 300.0;
    let Celcius:f32 = Kelvin - 273.15;

    println!("{}",Celcius);


    let grade: char = 'A';
    let symbol: char = '₹';
    let emoji: char = '🦀';

    println!("{}", grade);
    println!("{}", symbol);
    println!("{}", emoji);
    
    
    let employee_ids: [u32; 4] = [101, 102, 103, 104];
    println!("First employee: {}", employee_ids[0]);
    println!("Second employee: {}", employee_ids[1]);
}