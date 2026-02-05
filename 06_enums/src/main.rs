
// fn main(){
//     enum IpAddrKind{
//     V4,
//     V6
// }

// struct IpAddr {
//     kind : IpAddrKind,
//     address : String,
// }

//     let home = IpAddr{
//         kind : IpAddrKind::V4,
//         address : String::from("127.0.0.0"),
//     };

//     let loopback = IpAddr{
//         kind: IpAddrKind::V6,
//         address : String:::from("128.0.0.1")
//     };
// }


//  Representing the same concept with using only Enum...

fn main() {
    enum IpAddr{
        V4(String),
        V6(String),
    }

    let home = IpAddr::V4(String::from("127.0.0.0"));
    let loopback = IpAddr::V6(String::from("128.0.0.1"));

}
