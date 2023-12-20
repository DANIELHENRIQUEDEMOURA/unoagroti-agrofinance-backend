pub mod agencia;
pub mod autenticacao;
pub mod banco;
pub mod centro_custo;
pub mod cliente_fornecedor;
pub mod conta;
pub mod db;
pub mod duplicata;
pub mod duplicata_parcela;
pub mod duplicata_parcela_hist;
pub mod estado;
pub mod estoque;
pub mod estoque_produto;
pub mod fazenda;
pub mod municipio;
pub mod pessoa;
pub mod pessoa_fisica;
pub mod produto;
pub mod produto_valor;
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

#[macro_export]
macro_rules! match_ok_return_agro_err {
    ($e:expr) => {
        match $e {
            Ok(e) => e,
            Err(err) => return Err(AgroError::Diesel(err)),
        }
    };
}
pub use match_ok_return_agro_err;
