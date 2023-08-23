pub mod agencia;
pub mod autenticacao;
pub mod banco;
pub mod caixa;
pub mod centro_custo;
pub mod conta;
pub mod db;
pub mod duplicata;
pub mod estado;
pub mod fazenda;
pub mod municipio;
pub mod operacao;
pub mod produto;
pub mod safra;
pub mod tipo;
pub mod usuario;

use crate::actors::db::DbActor;
use actix::Addr;

pub struct AppState {
    pub db: Addr<DbActor>,
}
