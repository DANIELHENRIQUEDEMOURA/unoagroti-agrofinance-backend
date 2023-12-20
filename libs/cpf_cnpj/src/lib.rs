pub mod cnpj;
pub mod cpf;

fn monta_numbers(valor: &str) -> Vec<char> {
    let cpf_chars = valor
        .chars()
        .filter(|s| !"./-".contains(s.to_owned()))
        .collect::<Vec<_>>();

    let cpf_len = cpf_chars.len();
    let mut cpf_chars_padded = vec!['0'; 11];

    if cpf_len > 0 {
        let copy_len = if cpf_len >= 11 { 11 } else { cpf_len };
        cpf_chars_padded[(11 - copy_len)..].copy_from_slice(&cpf_chars[(cpf_len - copy_len)..]);
    }

    cpf_chars_padded
}
