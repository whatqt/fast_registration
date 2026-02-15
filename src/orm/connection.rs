use sea_orm::{
    DatabaseConnection,
    Database,
    DbErr,
};

// use crate::orm::connection;

// pub async fn connection_db() -> Result<DatabaseConnection, DbErr>{
pub async fn connection_db() -> DatabaseConnection{
    let connection: Result<DatabaseConnection, DbErr> = Database::connect("postgres://habrpguser:1234@127.0.0.1:5432/hello_server").await;
    match connection{
        Ok(connect) => connect,
        Err(err_message) => panic!("Произошла ошибка при подключение БД: {}", err_message)
    }
    // let connection: DatabaseConnection = Database::connect("postgres://habrpguser:1234@127.0.0.1:5432/hello_server").await?;
    // Ok(connection)
}