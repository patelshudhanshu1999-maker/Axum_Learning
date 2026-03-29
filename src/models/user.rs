// #[derive()] is the attribute. Serialize and Deserialize are the traits.
// The attribute tells the compiler to auto-implement those traits for your struct.

#[derive(serde::Serialize, serde::Deserialize)]
pub struct User {
    #[serde(rename = "_id")]
    pub id: mongodb::bson::oid::ObjectId,
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct RegisterUser {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LoginUser {
    pub email: String,
    pub password: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LoginResponse {
    pub user: String,
    pub id: mongodb::bson::oid::ObjectId,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct EmailQuery {
    pub email: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct RegisterResponse {
    pub user: String,
    pub id: mongodb::bson::oid::ObjectId,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct LogoutResponse {
    pub message: String,
}
