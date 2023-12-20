use actix_session::Session;
use actix_web::{
    get, post,
    web::{self, Data},
    HttpResponse, Responder,
};
use serde::Deserialize;

use crate::actors::{autenticacao::Autenticar, AppState};

#[derive(Deserialize)]
struct InfoEntrar {
    login: String,
    senha: String,
}

// ResType: SessaoUsuarioAutenticado
#[post("/entrar")]
async fn entrar(
    info: web::Json<InfoEntrar>,
    session: Session,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    let login = info.login.clone();
    let senha = info.senha.clone();

    // TODO: Se já tem usuário não tem porque logar de novo

    match db.send(Autenticar { login, senha }).await {
        Ok(resp) => match resp {
            Some(info_sessao) => {
                if let Err(_) = session.insert("usuario_id", info_sessao.usuario_id) {
                    return HttpResponse::InternalServerError().finish();
                }

                if let Err(_) = session.insert("entidade_id", info_sessao.entidade_sessao.id) {
                    return HttpResponse::InternalServerError().finish();
                }

                HttpResponse::Ok().json(info_sessao)
            }
            None => HttpResponse::BadRequest().body("Credenciais inválidas"),
        },
        _ => HttpResponse::InternalServerError().finish(),
    }
}

// ResType: None
#[get("/sair")]
async fn sair(session: Session) -> impl Responder {
    session.clear();
    HttpResponse::Ok()
}

// ResType: None
#[get("/estou_logado")]
async fn estou_logado(session: Session) -> impl Responder {
    match session.get::<i32>("usuario_id") {
        Ok(usuario_id) => match usuario_id {
            Some(_) => HttpResponse::Ok(),
            None => HttpResponse::Unauthorized(),
        },
        _ => HttpResponse::InternalServerError(),
    }
}
