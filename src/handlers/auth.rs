use crate::models::user::{
    EmailQuery, LoginResponse, LoginUser, LogoutResponse, RegisterResponse, RegisterUser, User,
};
use ::axum::http::StatusCode;
use ::axum::{Extension, Json};
use ::mongodb::Client;
use mongodb::bson::doc;

pub async fn register(
    Extension(client): Extension<Client>,
    Json(payload): Json<RegisterUser>,
) -> Result<Json<RegisterResponse>, (StatusCode, String)> {
    if payload.email.is_empty() || payload.password.is_empty() || payload.name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "All fields are required".to_string(),
        ));
    }

    let db = client.database("Users");
    let collection = db.collection::<User>("users");

    let user = User {
        id: mongodb::bson::oid::ObjectId::new(),
        name: payload.name,
        email: payload.email,
        password: payload.password,
    };

    match collection.insert_one(&user).await {
        Ok(_) => Ok(Json(RegisterResponse {
            user: user.name,
            id: user.id,
        })),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }

    // match collection.insert_one(&user).await {
    //     Ok(_) => Ok(Json(RegisterResponse {
    //         user: user.name,
    //         id: user.id,
    //     })),
    //     Err(e) => {
    //         let error_string = e.to_string();
    //         // E11000 is the MongoDB error code for duplicate key
    //         if error_string.contains("E11000 duplicate key error") {
    //             Err((
    //                 StatusCode::CONFLICT,
    //                 "User with this email already exists".to_string(),
    //             ))
    //         } else {
    //             Err((StatusCode::INTERNAL_SERVER_ERROR, error_string))
    //         }
    //     }
    // }
}

pub async fn login(
    Extension(client): Extension<Client>,
    Json(payload): Json<LoginUser>,
) -> Result<Json<LoginResponse>, (StatusCode, String)> {
    if payload.email.is_empty() || payload.password.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "All fields are required".to_string(),
        ));
    }

    let db = client.database("Users");
    let collection = db.collection::<User>("users");

    // general query
    // let user = collection.find_one(doc! {"email": payload.email}).await;

    // specific query using hardcoded struct
    // (Commented out for optimization: replaces EmailQuery struct & to_document with direct doc! macro)
    /*
    let email_filter = EmailQuery {
        email: payload.email.clone(),
    };
    // 2. Convert the struct into a BSON Document format
    let filter_doc = mongodb::bson::to_document(&email_filter).unwrap();
    // 3. Pass it to the database
    let user = collection.find_one(filter_doc).await;
    */

    // Optimized: Uses the `doc!` macro directly with a reference (`&payload.email`) 
    // to avoid an unnecessary string clone and extra serialization steps.
    // We also use a `projection` to only fetch exactly what we need (name, password, _id),
    // which reduces the amount of data transferred from the database to your server.
    let user = collection
        .find_one(doc! { "email": &payload.email })
        .projection(doc! { "name": 1, "password": 1, "_id": 1 })
        .await;

    match user {
        Ok(Some(user)) => {
            if user.password == payload.password {
                Ok(Json(LoginResponse {
                    user: user.name,
                    id: user.id,
                }))
            } else {
                Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string()))
            }
        }
        Ok(None) => Err((StatusCode::UNAUTHORIZED, "Invalid credentials".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn logout() -> Result<Json<LogoutResponse>, (StatusCode, String)> {
    Ok(Json(LogoutResponse {
        message: "Logged out successfully".to_string(),
    }))
}
