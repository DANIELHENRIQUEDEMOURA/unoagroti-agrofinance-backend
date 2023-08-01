use actix_session::Session;
use actix_web::{get, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    id: i32,
    nome: String,
    login: String,
}

#[get("/session")]
async fn test(session: Session) -> impl Responder {
    let count = match session.get::<i32>("counter") {
        Ok(Some(count)) => count,
        Ok(None) => 0,
        Err(_) => return HttpResponse::InternalServerError().json("Something went wrong"),
    };

    if let Err(_) = session.insert("counter", count + 1) {
        return HttpResponse::InternalServerError().json("Something went wrong");
    }

    HttpResponse::Ok().json(format!("ok {}", count))
}

#[get("/session/set_usuario")]
async fn test_set_usuario(session: Session) -> impl Responder {
    if let Err(_) = session.insert(
        "Usuario",
        User {
            id: 123,
            nome: "Lucas".to_string(),
            login: "lucas@tafarel.com.br".to_string(),
        },
    ) {
        return HttpResponse::InternalServerError().json("Something went wrong");
    }

    HttpResponse::Ok().json("ok")
}

#[get("/session/get_usuario")]
async fn test_get_usuario(session: Session) -> impl Responder {
    let user = match session.get::<Option<User>>("Usuario") {
        Ok(Some(user)) => user,
        Ok(None) => None,
        Err(_) => return HttpResponse::InternalServerError().json("Something went wrong"),
    };

    let user_id = match session.get::<i32>("Usuario.id") {
        Ok(Some(user)) => user,
        Ok(None) => 0,
        Err(_) => return HttpResponse::InternalServerError().json("Something went wrong"),
    };

    HttpResponse::Ok().json(format!("ok {:?} - {}", user, user_id))
}
