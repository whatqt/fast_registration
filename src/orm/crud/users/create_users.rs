use sea_orm::{
    Set, 
    ActiveModelTrait,
    DbErr,
    DatabaseConnection
};
use crate::orm::connection;
use crate::orm::models::users;
use crate::auth::password_hashing::hash_psw;

pub async fn create_user(
    username: &str, 
    email: &str, 
    password_str: &String, 
    jwt_refresh_token: &str
)  -> users::Model{
    let password = hash_psw(&password_str).await.into_bytes();
    let users_model: users::ActiveModel = users::ActiveModel {
        username: Set(username.to_owned()),
        email: Set(email.to_owned()),
        password: Set(password.to_owned()),
        jwt_refresh_token: Set(jwt_refresh_token.to_owned()),
        ..Default::default()
    };
    let db: DatabaseConnection = connection::connection_db().await;
    let users_model: Result<users::Model, DbErr> = users_model.insert(&db).await;
    match users_model {
        Ok(obj) => obj,
        Err(err_message) => panic!(
            "Произошла ошибка при создание пользователей: {}", 
            err_message
        )
    }
}
