// This loop will continuously print the stringg until we stop it with ctrl+C  

// fn main() {
//     loop {
//         println!("Hello, I'm Shreyash")
//     }
// }

// Returning values from loops:

fn main() {
    let mut count = 0;

    let result = loop {
        count += 1;
        println!("{count}");

        if count == 10 {
            break count *2;
        }
    };

    println!("{result}");
    println!("The loop is ended");
}