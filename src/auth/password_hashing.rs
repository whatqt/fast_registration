use argon2::{
    password_hash::{
        rand_core::OsRng,
        PasswordHasher, SaltString,
        Salt
    },
    Argon2
};

pub async fn hash_psw(
    password: &String,
) -> String{
    // кароче тут неправильно я возвращаю, так как 
    // PasswordHash<'a> — это borrowed структура
    // Она не владеет строками — она на них ссылается. 
    let salt_str = SaltString::generate(&mut OsRng);
    let salt: Salt = salt_str.as_salt();
    let argon2 = Argon2::default();
    let hash: String = argon2.hash_password(password.as_bytes(), salt).unwrap().to_string();
    hash
}