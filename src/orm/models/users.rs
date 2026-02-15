use sea_orm::{
    entity::prelude::*,
};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: u32,
    pub username: String,
    pub email: String,
    pub password: Vec<u8>,
    pub jwt_refresh_token: String,
}

impl ActiveModelBehavior for ActiveModel {}


