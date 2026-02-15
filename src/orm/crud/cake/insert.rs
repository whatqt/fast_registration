use sea_orm::{
    Set, 
    ActiveModelTrait,  
    DbErr,
    DatabaseConnection
};
use crate::orm::models::cake;
use crate::orm::connection;

pub async fn insert_data(input_name: &str) -> cake::Model {
    let cake_model = cake::ActiveModel {
        name: Set(input_name.to_owned()),
        ..Default::default() // заполняем все оставшиеся поля дефолтныеми значениями, а именно "NotSet"
    };
    let db: DatabaseConnection = connection::connection_db().await;
    let cake_model: Result<cake::Model, DbErr> = 
    cake_model.insert(&db).await;
    let _ = db.close().await.unwrap();
    match cake_model {
        Ok(obj) => obj,
        Err(err_message) => panic!("Произошла ошибка при insert в таблицу Cake {}", err_message)
    }
}