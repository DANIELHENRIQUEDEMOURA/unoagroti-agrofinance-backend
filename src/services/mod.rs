pub mod agencia;
pub mod banco;
pub mod centro_custo;
pub mod cliente_fornecedor;
pub mod conta;
pub mod conta_bancaria;
pub mod duplicata;
pub mod duplicata_detalhe;
pub mod duplicata_parcela;
pub mod duplicata_parcela_hist;
pub mod email;
pub mod entidade;
pub mod estado;
pub mod estoque;
pub mod estoque_produto;
pub mod fazenda;
pub mod files;
pub mod moeda;
pub mod municipio;
pub mod pessoa;
pub mod pessoa_fisica;
pub mod pessoa_juridica;
pub mod produto;
pub mod produto_valor;
pub mod safra;
pub mod safra_uso_produto;
pub mod telefone;
pub mod tipo;
pub mod unidade_medida;
pub mod usuario;
pub mod usuario_configuracao;
pub mod usuario_entidade;

pub fn current_timestamp() -> chrono::NaiveDateTime {
    chrono::Utc::now().naive_utc()
}

pub fn limpa_numero(valor: String) -> String {
    let mut result = String::new();

    for c in valor.chars() {
        if c.is_digit(10) {
            result.push(c);
        }
    }

    remover_zero_esquerda(result)
}

pub fn remover_zero_esquerda(valor: String) -> String {
    let mut chars = valor.chars();
    let mut result = String::new();

    while let Some(c) = chars.next() {
        if c != '0' {
            result.push(c);
            while let Some(next_char) = chars.next() {
                result.push(next_char);
            }
            break;
        }
    }

    result
}

diesel::sql_function! {
    fn coalesce<T: diesel::sql_types::Foldable> (x: diesel::sql_types::Nullable<T>, y: T) -> T;
}
