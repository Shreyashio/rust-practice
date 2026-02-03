// Structs: Struct in Rust is a user-defined data type that groups related data fields into a single unit.
// just remember: It is a clean way to organize variable

// struct Student {
//     name : String,
//     roll_no : u32, 
//     present : bool,
// }

// fn main() {
//     let student1 = Student {
//         name : String::from("Shreyash"),
//         roll_no : 153, 
//         present : true,
//     };
//     println!("{} having roll number {} is present today {}", student1.name, student1.roll_no, student1.present);
// }


//  Using  field init Shorthand : So Rust is smart that if the field name and variable name is same so we can write it as line 40, 41

// struct Student {
//     name : String,
//     email: String,
//     roll_no : u32, 
//     present : bool,
// }

// fn student_details(name: String , email: String) -> Student {
//     Student { 
//         name, //  without shorthand: name: name, so field name and variable name is same
//         email, //  without shorthand: email: email, so field name and variable name is same
//         roll_no: 153,
//         present : true,
//      }
// }

// fn main() {
//     let student1 = student_details(
//         String::from("Shreyash Raut"),
//         String::from("shreyash@gmail.com")
//     );
//     println!("Student 1 is having name {}, with email {}", student1.name, student1.email);
// }


// fn main() {
//     let width1 = 30;
//     let height1 = 50;

//     println!("The area of the rectangle is {}", area(width1, height1));
// }

// fn area(width: u32, height:u32)->u32 {
//     width*height
// }

//  Refactoring the following program with Tupels

// fn main() {
//     let rect1 = (30, 50);
    
//     println!("Area of the rectangle is {}", area(rect1));
// }

// fn area(dimensions: (u32, u32))->u32 {
//     dimensions.0*dimensions.1 
// }


//  Again Refactoring with Structs

// struct Rectangle {
//     width: u32,
//     height: u32,
// }

// fn main() {
//     let rect1 = Rectangle {
//         width: 30,
//         height: 50,
//     };

//     println!(
//         "The area of the rectangle is {} square pixels.",
//         area(&rect1)
//     );
// }

// fn area(rectangle: &Rectangle) -> u32 {
//     rectangle.width * rectangle.height
// }


//  Implementation On Structs

struct Rect {
    width: f32,
    height: f32,
}

impl Rect{
    fn area(&self)->f32 {
        return self.width*self.height;
    }

    fn perimeter(&self)-> f32 {
        return 2.0 * (self.width+self.height);
    }
}

fn main() {
    let r= Rect{
        width : 12.0,
        height : 13.0,
    };

    println!("{},{}", r.width, r.height);
    println!("The Area of the rectangle is {}", r.area());
    println!("The Perimeter of the rectangle is {}", r.perimeter());
}
