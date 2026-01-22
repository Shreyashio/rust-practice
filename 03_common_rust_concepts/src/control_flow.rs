// Control Flow: The ability to run some code depending on whether a condition is true and 
// the ability to run some code repeatedly while a condition is true are basic building blocks 
// in most programming languages.

// fn main() {
//     let name = String::from("Shreyash");

//     if name.len() > 5 {
//         println!("My name is {name}");
//     } else {
//         println!("Error cannot print name");
//     }
// }


// Handling multiple conditions with else if

fn main() {
    let marks = 90;

    if marks >= 90  {
        println!("You got Grade A");
    } else if marks >= 70  {
        println!("You got Grade B");
    } else if marks >= 50  {
        println!("You got Grade C");
    } else if marks >= 35  {
        println!("You got Grade D");
    } else {
        println!("Failed!!");
    }
}

