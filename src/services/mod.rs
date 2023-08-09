pub mod agencia;
pub mod banco;
pub mod caixa;
pub mod centro_custo;
pub mod cliente;
pub mod conta;
pub mod conta_bancaria;
pub mod duplicata;
pub mod duplicata_detalhe;
pub mod duplicata_detalhe_hist;
pub mod email;
pub mod entidade;
pub mod estado;
pub mod estoque;
pub mod estoque_produto;
pub mod fazenda;
pub mod fornecedor;
pub mod historico;
pub mod lancamento_financeiro;
pub mod moeda;
pub mod municipio;
pub mod operacao;
pub mod operacao_variacao;
pub mod pessoa;
pub mod pessoa_fisica;
pub mod pessoa_juridica;
pub mod produto;
pub mod produto_forma_aplicacao;
pub mod produto_valor;
pub mod safra;
pub mod safra_uso_produto;
pub mod telefone;
pub mod tipo;
pub mod usuario;
pub mod usuario_configuracao;
pub mod usuario_entidade;

pub fn current_timestamp() -> chrono::NaiveDateTime {
    chrono::Utc::now().naive_utc()
}
