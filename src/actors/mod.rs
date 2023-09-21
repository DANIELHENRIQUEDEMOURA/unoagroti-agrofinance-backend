pub mod agencia;
pub mod autenticacao;
pub mod banco;
pub mod caixa;
pub mod centro_custo;
pub mod conta;
pub mod db;
pub mod duplicata;
pub mod estado;
pub mod estoque;
pub mod fazenda;
pub mod fornecedor;
pub mod municipio;
pub mod operacao;
pub mod pessoa;
pub mod produto;
pub mod safra;
pub mod safra_uso_produto;
pub mod tipo;
pub mod usuario;

use crate::actors::db::DbActor;
use actix::Addr;

pub struct AppState {
    pub db: Addr<DbActor>,
}

#[macro_export]
macro_rules! match_ok_return_err {
    ($e:expr) => {
        match $e {
            Ok(e) => e,
            Err(err) => return Err(err),
        }
    };
}
pub use match_ok_return_err;
