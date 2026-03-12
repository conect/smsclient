extern crate hyper;

use std::io::Read;

use hyper::Client;
use hyper::header::Connection;

fn fetch_url(url: &str) -> Result<String, Box<std::error::Error>> {
    let client = Client::new();

    let mut res = client.get(url)
        .header(Connection::close())
        .send()?;

    let mut body = String::new();
    res.read_to_string(&mut body)?;

    Ok(body)
}

fn main() {
    let url = "http://rust-lang.org/";

    match fetch_url(url) {
        Ok(body) => println!("Response: {}", body),
        Err(e) => eprintln!("Error fetching {}: {}", url, e),
    }
}
