
use crate::orm::crud::cake::insert;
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
pub struct CakeStructure{
    name: String,
}

#[derive(Serialize)]
pub struct ResponseYourProfile{
    response: String,
}

// pub async fn your_profile(Json(payload): Json<CakeStructure>) -> Json<HashMap<&'static str, String>>{ # где возвращается только джейсонка
pub async fn your_profile(Json(payload): Json<CakeStructure>) -> impl IntoResponse{
    insert::insert_data(&payload.name).await;

    let response: ResponseYourProfile = ResponseYourProfile{
        response: "Запись была занесена в базу данных".to_string()
    };
    
    (StatusCode::ACCEPTED, Json(response))

}



// кароче, гпт хуйню писать начал. Обработчик должен возвращать IntoResponse, чтоб тот удачно цеплялся к роутеру, ибо тот ждёт только IntoResponse.
