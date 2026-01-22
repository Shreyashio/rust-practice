// fn main() {
//     let x = 5;
//     println!("The value of x is: {x}");
//     x = 6;
//     println!("The value of x is: {x}");
// }
// this code won't work we didn't specified the Mutability of variable x,
// it will throw an error.


// Corrected code: make the variable Mutable
// fn main() {
//      let mut x = 5;
//     println!("The value of x is: {x}");
//     x = 6;
//     println!("The value of x is: {x}");
// }


// Shadowing:
// fn main() {
//     let x = 3; //Firstly the calue of x is 3

//     let x = x + 2;  // Now after adding 2 in x it became 5

//     {
//         let x = x * 2; // Now it became 5*2=10
//         println!("The value of x in the inner scope is: {x}");
//         // It will print the inner scope value i.e 10 
//     }

//     println!("The value of x is: {x}");
//     // Then it will print the outer scope value of x i.e 5
// }


//  Data types in Rust: Refer rust book

//  Functions:

// fn main() {
//     println!("Hello World!!");

//     another_func(); // We are calling the another_func() inside ther main function
// }

// fn another_func()  {
//     println!("This is another_function");
// }


//  Functions with parameters:

// fn main() {
//     println!("Hello world!");

//     let result = sum(2, 6);
//     println!("{}", result)
// }
// // You need to specify that the paramaters that you are giving should be u32, i32 or etc.,
// // and you have to tell what is going to be tha output it depends on the parameters,
// // that it canbe naything like a u32, or a boolean value
// fn sum(a:u32,  b:u32)-> u32 {
//     return a+b;
// }

