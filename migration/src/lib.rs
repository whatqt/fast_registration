pub use sea_orm_migration::prelude::*;

mod m20260202_040737_create_cake_table;
mod m20260209_092813_create_users_table;


pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260202_040737_create_cake_table::Migration),
            Box::new(m20260209_092813_create_users_table::Migration),
        ]
    }
}
