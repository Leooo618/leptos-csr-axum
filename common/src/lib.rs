#![allow(unused)]

mod todo;
pub use todo::*;

mod page;
pub use page::*;

pub fn get_server_ip() -> String {
    std::env::var("SERVER_IP").unwrap_or("127.0.0.1".into())
}

pub fn get_server_port() -> u16 {
    std::env::var("SERVER_PORT")
        .unwrap_or("3000".into())
        .parse()
        .unwrap_or(3000)
}
