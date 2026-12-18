pub fn Employee_Profile(){
    let (Name, Employee_ID, Age, Salary, Active, Grade):(&str,u32 ,i32, f32, bool, char)  = ("Aryan Baral", 1001, 25, 75000.50, true, 'A');
    let Employee_Ids: [u32; 5] = [1001, 1002, 1003, 1004, 1005];
    println!("========== EMPLOYEE PROFILE ==========");
    println!("Name : {}", Name);
    println!("Employee ID : {}", Employee_ID);
    println!("Salary : {}", Salary);
    println!("Active : {}", Active);
    println!("Grade : {}", Grade);
    println!("========== EMPLOYEE SUMMARY ==========");
    println!("... \n");
    println!("========== EMPLOYEE ID LIST ==========");
    println!("{:?}", Employee_Ids);


}