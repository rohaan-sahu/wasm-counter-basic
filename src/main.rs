use actix_web::{App,HttpServer};
use actix_files::Files;

#[actix_web::main]
async fn main()->std::io::Result<()> {
	println!("Server is running at http://localhost:8081");

	HttpServer::new(|| {
		App::new()
			.service(Files::new("/pkg","./wasm/pkg"))
			.service(Files::new("/","./static").index_file("index.html"))
	})
	.bind("127.0.0.1:8081")?
	.run()
	.await
}
