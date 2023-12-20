use std::collections::HashMap;

use actix_session::Session;
use actix_web::{delete, put, web};
use actix_web::{get, post, web::Data, HttpResponse, Responder};
use serde::Deserialize;

use crate::actors::AppState;

use crate::actors::usuario::Atualizar as UsuarioAtualizar;
use crate::actors::usuario::Criar as UsuarioCriar;
use crate::actors::usuario::Inativar as UsuarioInativar;
use crate::actors::usuario::Listar as UsuarioListar;
use crate::actors::usuario::Pegar as UsuarioPegar;
use crate::actors::usuario::UsuarioConfiguracaoListar;
use crate::actors::usuario::UsuarioConfiguracaoSalvar;

use crate::models::telefone::InfoNovoTelefone;

#[derive(Deserialize)]
struct InfoNovo {
    nome: String,
    login: String,
    senha: String,
    telefone: Option<InfoNovoTelefone>,
}

#[derive(Deserialize)]
struct InfoAtualizar {
    id: i32,
    nome: String,
    login: String,
    senha: String,
    telefone: Option<InfoNovoTelefone>,
}

#[derive(Deserialize)]
struct InfoSalvarConfiguracao {
    chave: String,
    valor: String,
}

// ResType: Usuario
#[post("/usuario")]
async fn criar(
    session: Session,
    info: web::Json<InfoNovo>,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    let nome = info.nome.clone();
    let login = info.login.clone();
    let senha = info.senha.clone();
    let telefone = info.telefone.clone();

    match db
        .send(UsuarioCriar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
            nome,
            login,
            senha,
            telefone,
        })
        .await
    {
        Ok(Ok(usuario)) => HttpResponse::Ok().json(usuario),
        Ok(Err(error)) => match error {
            crate::services::usuario::ErroSalvar::NomeDeUsuarioEmUso => {
                HttpResponse::BadRequest().json("Esse nome de usuário já está em uso")
            }
            crate::services::usuario::ErroSalvar::OutroErro(error) => {
                HttpResponse::InternalServerError().json(format!("{}", error))
            }
        },
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: UsuarioFE
#[get("/usuario/{id}")]
async fn pegar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(UsuarioPegar { id: *id }).await {
        Ok(Ok(usuario)) => HttpResponse::Ok().json(usuario),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Usuario
#[put("/usuario")]
async fn atualizar(info: web::Json<InfoAtualizar>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    let nome = info.nome.clone();
    let login = info.login.clone();
    let senha = info.senha.clone();
    let telefone = info.telefone.clone();

    match db
        .send(UsuarioAtualizar {
            id: info.id,
            nome,
            login,
            senha,
            telefone,
        })
        .await
    {
        Ok(Ok(usuario)) => HttpResponse::Ok().json(usuario),
        Ok(Err(error)) => match error {
            crate::services::usuario::ErroSalvar::NomeDeUsuarioEmUso => {
                HttpResponse::BadRequest().json("Esse nome de usuário já está em uso")
            }
            crate::services::usuario::ErroSalvar::OutroErro(error) => {
                HttpResponse::InternalServerError().json(format!("{}", error))
            }
        },
        Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Usuario
#[delete("/usuario/{id}")]
async fn inativar(id: web::Path<i32>, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db.send(UsuarioInativar { id: *id }).await {
        Ok(Ok(usuario)) => HttpResponse::Ok().json(usuario),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: Vec<UsuarioFE>
#[get("/usuarios")]
async fn listar(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(UsuarioListar {
            entidade_id: crate::api::pegar_entidade_id_sessao(&session),
        })
        .await
    {
        Ok(Ok(usuarios)) => HttpResponse::Ok().json(usuarios),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: UsuarioConfiguracao
#[post("/usuario/configuracao")]
async fn salvar_configuracao(
    info: web::Json<InfoSalvarConfiguracao>,
    session: Session,
    state: Data<AppState>,
) -> impl Responder {
    let db = state.as_ref().db.clone();

    let chave = info.chave.clone();
    let valor = info.valor.clone();

    match db
        .send(UsuarioConfiguracaoSalvar {
            usuario_id: session.get::<i32>("usuario_id").unwrap().unwrap(),
            chave,
            valor,
        })
        .await
    {
        Ok(Ok(configuracao)) => HttpResponse::Ok().json(configuracao),
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}

// ResType: HashMap<String, String>
#[get("/usuario/configuracoes")]
async fn listar_configuracoes(session: Session, state: Data<AppState>) -> impl Responder {
    let db = state.as_ref().db.clone();

    match db
        .send(UsuarioConfiguracaoListar {
            usuario_id: session.get::<i32>("usuario_id").unwrap().unwrap(),
        })
        .await
    {
        Ok(Ok(configuracoes)) => {
            let mut dict_chave_valor: HashMap<String, String> = HashMap::new();

            for configuracao in configuracoes {
                dict_chave_valor.insert(configuracao.chave, configuracao.valor);
            }

            HttpResponse::Ok().json(dict_chave_valor)
        }
        _ => HttpResponse::InternalServerError().json("Something went wrong"),
    }
}
