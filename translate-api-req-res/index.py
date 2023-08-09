import re
import os


caminho_base_arquivos_api_rust = './src/api/'
caminho_base_arquivos_api_ts = '../agro-finance-front/agro-frontend-react-ts/src/lib/request/'
# caminho_base_arquivos_api_ts = './translate-api-req-res/'

arquivos_api = os.listdir(caminho_base_arquivos_api_rust)
# arquivos_api = ['agencia.rs']
map_tipos = {
    'i32': 'number',
    'String': 'string',
    'bigdecimal::BigDecimal': 'number',
    'chrono::NaiveDate': 'Date',

    'Option<i32>': 'Option<i32>',
    'Option<bool>': 'Option<bool>',
    'Option<chrono::NaiveDate>': 'Option<chrono::NaiveDate>',
    'Option<String>': 'Option<String>'
}

def monta_struct(conteudo: str):
    nome = conteudo[:conteudo.find('\n')].replace('struct ', '').replace(' {', '')
    campos = {}

    list_campos = conteudo[conteudo.find('\n'):].replace(' ', '').replace(',', '').replace('}', '').split()
    for campo in list_campos:
        n, t = campo.split(':', 1)
        campos[n] = map_tipos[t]

    return nome, campos


def monta_route(structs: dict, conteudo: str):
    rota = {
        'url': None,
        'tipo': None,
        'fn': None
    }
    url_e_tipo_req = conteudo[:conteudo.find('\n')]

    rota['url'] = url_e_tipo_req[url_e_tipo_req.find('("')+2:-3]
    rota['tipo'] = url_e_tipo_req[2:url_e_tipo_req.find('("')]

    funcoes = re.findall(r'(async\ fn\ \w+(\([\s\S]*?\))\ ->\ impl\ Responder\ {)', conteudo)
    for funcao, parametros_funcao in funcoes:
        rota['fn'] = funcao[9:funcao.find('(')]
        lista_parametros = parametros_funcao[1:-1].replace('\n', '').replace(' ', '').split(',')

        for parametro in lista_parametros:
            if not parametro or parametro in ['state:Data<AppState>', 'session:Session']:
                continue

            if not 'params' in rota:
                rota['params'] = {}

            nome_parametro = parametro.split(':')[0]
            info_parametro = parametro[parametro.find('<')+1:-1]

            tipo_parametro = map_tipos.get(info_parametro)
            if not tipo_parametro:
                tipo_parametro = structs[info_parametro]

            if type(tipo_parametro) == str:
                tipo_parametro = {nome_parametro: tipo_parametro}

            forma_envio_parametro = 'body' if parametro.find('web::Path') == -1 else 'route'
            
            rota['params'][forma_envio_parametro] = tipo_parametro

    return rota


def monta_arquivo(rotas):
    request_functions = []
    exports = []

    arquivo_final = ''

    for rota in rotas:
        nome_funcao = rota['url'].split('/')[1] + '_' + rota['fn']
        funcao = 'const ' + nome_funcao + ' = ('

        exports.append(nome_funcao)
        funcao_request = rota['tipo'] + 'Data'

        request_functions.append(funcao_request)

        if 'params' in rota:
            parametros = []

            if 'route' in rota['params']:
                for parametro_nome, parametro_tipo in rota['params']['route'].items():
                    parametros.append(parametro_nome + ': ' + parametro_tipo)

            if 'body' in rota['params']:
                campos = []
                tipo_param_body = nome_funcao.replace("_", " ").title().replace(" ", "") + 'Req'

                arquivo_final += 'export type ' + tipo_param_body + ' = { '

                for parametro_body_nome, parametro_body_tipo in rota['params']['body'].items():
                    campos.append(f'{parametro_body_nome}: {parametro_body_tipo}')

                arquivo_final += ', '.join(campos)
                arquivo_final += ' }\n\n'

                parametros.append('body: ' + tipo_param_body)

            funcao += ', '.join(parametros)

        funcao += ') => ' + funcao_request + '(`' + rota['url'].replace('{', '${') + '`'

        funcao += (', body' if funcao.find('body: ') != -1 else '') + ')'

        arquivo_final += funcao
        arquivo_final += '\n\n'

    return 'import { ' + ', '.join(set(request_functions)) + ' } from "lib/request"\n\n' \
        + arquivo_final \
        + 'export { ' + ', '.join(exports) + ' }'


for arquivo_api in arquivos_api:
    structs = {}
    routes = []

    with open(caminho_base_arquivos_api_rust + arquivo_api) as arquivo:
        conteudo = arquivo.read()

        string_structs = re.findall(r'struct\ \w+\ *\{[\s\S]*?\}', conteudo)
        for string_struct in string_structs:
            nome, campos = monta_struct(string_struct)
            structs[nome] = campos
        
        string_routes = re.findall(r'(#\[(get|post|put|delete)\([\s\S]*? {)', conteudo)
        for string_route, _ in string_routes:
            routes.append(monta_route(structs, string_route))

    arquivo_final = monta_arquivo(routes)
    with open(caminho_base_arquivos_api_ts + arquivo_api.replace('rs', 'ts'), 'w') as arquivo:
        arquivo.write(arquivo_final)
