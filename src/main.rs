mod app;
mod orm;
mod auth;
use axum::{
    Router, routing::{get, post}
};
use app::{
    index::hello,
    frendly::your_frendly,
    profile::your_profile,
    registration::registration
};
use orm::{
    connection::connection_db
};



#[tokio::main]
async fn main() {
    // Создаем роутер
    
    let _connection_db = connection_db().await;
    let app = Router::new()
        .route("/", get(hello))
        .route("/frendly", get(your_frendly))
        .route("/profile", post(your_profile))
        .route("/create_profile", post(registration));
    
    let addr: &str = "localhost:3000";
    // Адрес сервера
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    println!("Server running at http://{}", addr);

    // Запуск HTTP-сервера
    axum::serve(listener, app).await.unwrap();


}


// async fn test() {
//     let url_db: &str = "postgres://rustTest:1234@localhost:5432/hello_server";
//     let mut opt = ConnectOptions::new(url_db);
//     let db: DatabaseConnection = Database::connect(opt).await?;


// }
