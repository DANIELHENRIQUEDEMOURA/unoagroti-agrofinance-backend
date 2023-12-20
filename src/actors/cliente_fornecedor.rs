use crate::{
    models::{
        cliente_fornecedor::{ClienteFornecedor, ClienteFornecedorFE, NovoClienteFornecedor},
        pessoa::{NovaPessoa, Pessoa},
        pessoa_fisica::{NovaPessoaFisica, PessoaFisica},
        pessoa_juridica::{NovaPessoaJuridica, PessoaJuridica},
    },
    types::{AgroError, AgroResult, PaginateResult},
};
use actix::{Handler, Message};
use diesel::prelude::*;

use super::db::DbActor;

#[derive(Message)]
#[rtype(result = "AgroResult<ClienteFornecedorFE>")]
pub struct Criar {
    pub nome: String,
    pub pessoa_fisica: Option<crate::api::cliente_fornecedor::SubInfoNovaPessoaFisica>,
    pub pessoa_juridica: Option<crate::api::cliente_fornecedor::SubInfoNovaPessoaJuridica>,
    pub inscricao_estadual: Option<String>,
    pub inscricao_municipal: Option<String>,
}

#[derive(Message)]
#[rtype(result = "QueryResult<ClienteFornecedorFE>")]
pub struct Pegar {
    pub id: i32,
}

#[derive(Message)]
#[rtype(result = "QueryResult<Vec<ClienteFornecedorFE>>")]
pub struct Listar {
    pub filtros: ListarFiltros,
}

#[derive(Message)]
#[rtype(result = "PaginateResult<Vec<ClienteFornecedorFE>>")]
pub struct Paginacao {
    pub filtros: PaginacaoFiltros,
    pub pagination: actix_web_pagination::Pagination,
}

pub struct ListarFiltros {
    pub id: Option<i32>,
    pub nome: Option<String>,
}

pub struct PaginacaoFiltros {
    pub nome: Option<String>,
    pub inscricao_municipal: Option<String>,
    pub inscricao_estadual: Option<String>,
}

impl Handler<Criar> for DbActor {
    type Result = AgroResult<ClienteFornecedorFE>;

    fn handle(&mut self, info: Criar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");

        conn.transaction(|mut t| {
            let pessoa = match info.pessoa_fisica.clone() {
                // Salvar PF
                Some(info_pf) => {
                    let pessoa_fisica =
                        crate::services::pessoa_fisica::pegar_pelo_cpf(&mut t, info_pf.cpf.clone());

                    match pessoa_fisica {
                        Ok(pessoa_fisica) => {
                            let pessoa_fisica = crate::match_ok_return_err!(
                                crate::services::pessoa_fisica::atualizar(
                                    &mut t,
                                    PessoaFisica {
                                        id: pessoa_fisica.id,
                                        pessoa_id: pessoa_fisica.pessoa_id,
                                        sobrenome: info_pf.sobrenome,
                                        cpf: info_pf.cpf,
                                    },
                                )
                            );

                            let pessoa = crate::match_ok_return_agro_err!(
                                crate::services::pessoa::pegar(&mut t, pessoa_fisica.pessoa_id)
                            );

                            crate::services::pessoa::atualizar(
                                &mut t,
                                Pessoa {
                                    id: pessoa.id,
                                    nome: info.nome.clone(),
                                    data_nascimento: pessoa.data_nascimento,
                                    criado_as: pessoa.criado_as,
                                },
                            )
                        }
                        Err(_) => {
                            let pessoa =
                                crate::match_ok_return_agro_err!(crate::services::pessoa::criar(
                                    &mut t,
                                    NovaPessoa {
                                        nome: info.nome.clone(),
                                        data_nascimento: None
                                    }
                                ));

                            let _ =
                                crate::match_ok_return_err!(crate::services::pessoa_fisica::criar(
                                    &mut t,
                                    NovaPessoaFisica {
                                        pessoa_id: pessoa.id,
                                        sobrenome: info_pf.sobrenome,
                                        cpf: info_pf.cpf
                                    }
                                ));

                            Ok(pessoa)
                        }
                    }
                }
                None => {
                    match info.pessoa_juridica.clone() {
                        // Salvar PJ
                        Some(info_pj) => {
                            let pessoa_juridica = crate::services::pessoa_juridica::pegar_pelo_cnpj(
                                &mut t,
                                info_pj.cnpj.clone(),
                            );

                            match pessoa_juridica {
                                Ok(pessoa_juridica) => {
                                    let pessoa_juridica = crate::match_ok_return_agro_err!(
                                        crate::services::pessoa_juridica::atualizar(
                                            &mut t,
                                            PessoaJuridica {
                                                id: pessoa_juridica.id,
                                                pessoa_id: pessoa_juridica.pessoa_id,
                                                razao_social: info_pj.razao_social,
                                                cnpj: info_pj.cnpj,
                                            },
                                        )
                                    );

                                    let pessoa = crate::match_ok_return_agro_err!(
                                        crate::services::pessoa::pegar(
                                            &mut t,
                                            pessoa_juridica.pessoa_id
                                        )
                                    );

                                    crate::services::pessoa::atualizar(
                                        &mut t,
                                        Pessoa {
                                            id: pessoa.id,
                                            nome: info.nome.clone(),
                                            data_nascimento: pessoa.data_nascimento,
                                            criado_as: pessoa.criado_as,
                                        },
                                    )
                                }
                                Err(_) => {
                                    let pessoa = crate::match_ok_return_agro_err!(
                                        crate::services::pessoa::criar(
                                            &mut t,
                                            NovaPessoa {
                                                nome: info.nome.clone(),
                                                data_nascimento: None
                                            }
                                        )
                                    );

                                    let _ = crate::match_ok_return_agro_err!(
                                        crate::services::pessoa_juridica::criar(
                                            &mut t,
                                            NovaPessoaJuridica {
                                                pessoa_id: pessoa.id,
                                                razao_social: info_pj.razao_social,
                                                cnpj: info_pj.cnpj
                                            }
                                        )
                                    );

                                    Ok(pessoa)
                                }
                            }
                        }
                        None => return Err(AgroError::Diesel(diesel::NotFound)),
                    }
                }
            };
            let pessoa = crate::match_ok_return_agro_err!(pessoa);

            let cf = crate::services::cliente_fornecedor::pegar_pela_pessoa_id(&mut t, pessoa.id);
            let cf = crate::match_ok_return_agro_err!(match cf {
                Ok(cf) => crate::services::cliente_fornecedor::atualizar(
                    &mut t,
                    ClienteFornecedor {
                        id: cf.id,
                        pessoa_id: pessoa.id,
                        inscricao_estadual: info.inscricao_estadual,
                        inscricao_municipal: info.inscricao_municipal,
                    },
                ),
                Err(_) => crate::services::cliente_fornecedor::criar(
                    &mut t,
                    NovoClienteFornecedor {
                        pessoa_id: pessoa.id,
                        inscricao_estadual: info.inscricao_estadual,
                        inscricao_municipal: info.inscricao_municipal,
                    },
                ),
            });

            let cpf = match info.pessoa_fisica.clone() {
                Some(info) => Some(info.cpf),
                None => None,
            };
            let cnpj = match info.pessoa_juridica.clone() {
                Some(info) => Some(info.cnpj),
                None => None,
            };

            Ok(ClienteFornecedorFE {
                id: pessoa.id,
                nome: info.nome,
                cpf,
                cnpj,
                inscricao_estadual: cf.inscricao_estadual,
                inscricao_municipal: cf.inscricao_municipal,
            })
        })
    }
}

impl Handler<Pegar> for DbActor {
    type Result = QueryResult<ClienteFornecedorFE>;

    fn handle(&mut self, info: Pegar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::cliente_fornecedor::pegar_fe(&mut conn, info.id)
    }
}

impl Handler<Listar> for DbActor {
    type Result = QueryResult<Vec<ClienteFornecedorFE>>;

    fn handle(&mut self, info: Listar, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::cliente_fornecedor::listar_fe_com_filtros(
            &mut conn,
            info.filtros.id,
            info.filtros.nome,
        )
    }
}

impl Handler<Paginacao> for DbActor {
    type Result = PaginateResult<Vec<ClienteFornecedorFE>>;

    fn handle(&mut self, info: Paginacao, _: &mut Self::Context) -> Self::Result {
        let mut conn = self.0.get().expect("Unable to get a connection");
        crate::services::cliente_fornecedor::paginate_fe(
            &mut conn,
            info.pagination,
            info.filtros.nome,
            info.filtros.inscricao_municipal,
            info.filtros.inscricao_estadual,
        )
    }
}
