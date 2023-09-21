pub mod agencia;
pub mod autenticacao;
pub mod banco;
pub mod caixa;
pub mod centro_custo;
pub mod conta;
pub mod contas_a_pagar;
pub mod estado;
pub mod estoque;
pub mod fazenda;
pub mod fornecedor;
pub mod municipio;
pub mod operacao;
pub mod pratica_agricola;
pub mod produto;
pub mod recomendacao_produto;
pub mod safra;
pub mod tipo;
pub mod usuario;

fn pegar_entidade_id_sessao(session: &actix_session::Session) -> i32 {
    session.get::<i32>("entidade_id").unwrap().unwrap()
}

fn pegar_usuario_id_sessao(session: &actix_session::Session) -> i32 {
    session.get::<i32>("usuario_id").unwrap().unwrap()
}
