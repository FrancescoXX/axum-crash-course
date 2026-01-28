use axum::{
    routing::{get,post},
    http::StatusCode,
    extract::Path,
    Json,
    Router
};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    mail: String,
}

#[tokio::main]
async fn main() {
    // build our application with a route
    let app = Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/users/{id", get(get_user))
        .route("/users", post(create_user));
    // run our app with hyper
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    // accept connections and serve requests
    axum::serve(listener, app).await.unwrap();
}

//get user by id
async fn get_user(Path(user_id): Path<u32>) -> Json<User> {
    // In a real application, you would fetch the user from a database
    let user = User {
        id: user_id,
        name: format!("User{}", user_id),
        mail: format!("user{}@example.com", user_id),
    };

    Json(user) // return Json(user);
}

//create a user
async fn create_user(Json(payload): Json<User>) -> (StatusCode, Json<User>) {
    // In a real application, you would save the user to a database
    println!("Creating user: {} with email: {}", payload.name, payload.mail);

    (StatusCode::CREATED, Json(payload)) // return created user
}