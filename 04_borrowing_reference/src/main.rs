// Can have so many Immutable references
// fn main() {
//     let s1 =  String::from("Shreyash");

//     let s2 = &s1; //Immutable references
//     let s3 = &s1;
//     let s4 = &s1;

//     println!("{}, {}, {}", s2, s3, s4) // o/p: Shreyash, Shreyash, Shreyash
// }

// Can have only one Mutable reference
// fn main() {
//     let mut s1 = String::from("Shreyash");

//     let s2 = &mut s1; // Can I have a mutable and an immutable reference together??
//     let s3 = &s1;     // Not in this Example It will throw an error 

//     println!("{s2},{s3}")
// }


// Mutable and Immutable reference together:
// fn main() {
//     let mut str = String::from("Shreyash");
//     let ref1 = &mut str ;   // Mutable reference 
//     ref1.push_str(" Raut"); // So what basically happens is that the lifespan of this mutable
//     println!("{}", ref1);   // reference ends here so you can use the immutbable ref 

//     let ref2 = &str; // Immutable reference 
//     println!("{}", ref2);

//     // But I can't write it like this 
//     // println!("{}, {}", ref2, ref1);
//     // This will throw an error
// }

