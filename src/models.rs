use serde::Deserialize;

#[derive(Deserialize)]
pub struct NewTask {
    pub title: String,
}

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}
