pub mod agencia;
pub mod autenticacao;
pub mod banco;
pub mod centro_custo;
pub mod cliente_fornecedor;
pub mod conta;
pub mod contas_pagar;
pub mod contas_receber;
pub mod estado;
pub mod estoque;
pub mod estoque_movimentacao;
pub mod fazenda;
pub mod fazenda_responsavel;
pub mod municipio;
pub mod pessoa;
pub mod pratica_agricola;
pub mod produto;
pub mod produto_valor;
pub mod safra;
pub mod tipo;
pub mod usuario;

fn pegar_entidade_id_sessao(session: &actix_session::Session) -> i32 {
    session.get::<i32>("entidade_id").unwrap().unwrap()
}

fn pegar_usuario_id_sessao(session: &actix_session::Session) -> i32 {
    session.get::<i32>("usuario_id").unwrap().unwrap()
}

#[macro_export]
macro_rules! api_match_action_default {
    ($e:expr) => {
        match $e {
            Ok(Ok(dados)) => HttpResponse::Ok().json(dados),
            Ok(Err(err)) => HttpResponse::BadRequest().body(format!(
                "{:?}",
                match err {
                    crate::types::AgroError::Diesel(err) =>
                        format!("Ocorreu uma falha não mapeada, contate o suporte! {}", err),
                    crate::types::AgroError::Custom(err) => err.to_string(),
                }
            )),
            Err(_) => HttpResponse::InternalServerError().json("Something went wrong"),
        }
    };
}
pub use api_match_action_default;
