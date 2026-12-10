use std::net::TcpListener; 
use std::io::Read;
fn main() {
	let listener = TcpListener::bind("127.0.0.1:7878").unwrap();
	for stream in listener.incoming(){
		let mut stream  = stream.unwrap();
		let mut buffer = [0; 1024];
		let count:  usize = stream.read(&mut buffer).unwrap();
		println!("Request: {}",String::from_utf8_lossy(&buffer[..count]));
		
   	} 
}
