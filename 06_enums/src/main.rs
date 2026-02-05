use std::str::pattern::StrSearcher;

fn main(){
    enum IpAddrKind{
    V4,
    V6
}

struct IpAddr {
    kind : IpAddrKind,
    address : String,
}

    let home = IpAddr{
        kind : IpAddrKind::V4,
        address : String::from("127.0.0.0"),
    };

    let loopback = IpAddr{
        kind: IpAddrKind::V6,
        address : String:::from("128.0.0.1")
    };
}

