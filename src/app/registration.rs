use crate::{orm::crud::users::create_users::create_user};
use axum::{
    Json, 
    http::{StatusCode},
    response::IntoResponse,
};
use serde::{
    Deserialize,
    Serialize,
};

#[derive(Debug, Deserialize)]
pub struct BodyInfoUser{
    username: String,
    email: String,
    // password: Vec<u8>,
    password: String,
    jwt_refresh_token: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseRegistration{
    response: String

}
pub async fn registration(
    Json(payload): Json<BodyInfoUser>
) -> impl IntoResponse{
    let user = create_user(
        &payload.username.to_owned(),
        &payload.email.to_owned(),
        &payload.password.to_owned(),
        &payload.jwt_refresh_token.to_owned(),
    ).await;
    match user{
        Ok(_) => {
            let response: ResponseRegistration = ResponseRegistration {
                response: "Пользователь был успешно создан".to_string()
            };
            (StatusCode::ACCEPTED, Json(response))
        },
        Err(err_msg) => {
            let info_respons: String = "Неудалось создать пользователя. Ошибка: ".to_string(); 
            let response: ResponseRegistration = ResponseRegistration {
                response: info_respons + &err_msg.to_string()
            };
            (StatusCode::NOT_ACCEPTABLE, Json(response))
        }
    }

}