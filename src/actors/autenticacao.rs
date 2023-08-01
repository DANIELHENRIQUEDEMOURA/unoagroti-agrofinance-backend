use actix::{Handler, Message};

use crate::types::SessaoUsuarioAutenticado;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "Option<SessaoUsuarioAutenticado>")]
pub struct Autenticar {
    pub login: String,
    pub senha: String,
}

impl Handler<Autenticar> for DbActor {
    type Result = Option<SessaoUsuarioAutenticado>;

    fn handle(&mut self, info: Autenticar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::usuario::autenticar(&mut conn, info.login, info.senha)
    }
}
