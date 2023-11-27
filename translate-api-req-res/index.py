import re
import os


caminho_base_arquivos_api_rust = './src/api/'
caminho_base_arquivos_api_ts = '../agro-finance-front/agro-frontend-react-ts/src/lib/request/'
# caminho_base_arquivos_api_ts = './translate-api-req-res/'

arquivos_struct = ['./src/models/' + a for a in os.listdir('./src/models/')]
arquivos_struct.append('./src/types.rs')
# arquivos_struct = []

arquivos_api = os.listdir(caminho_base_arquivos_api_rust)
# arquivos_api = ['municipio.rs']

map_tipos = {
    'i32': 'number',
    'i64': 'number',
    'String': 'string',
    'bigdecimal::BigDecimal': 'number',
    'chrono::NaiveDate': 'Date',
    'bool': 'boolean',
    'i16': 'number',
    'chrono::NaiveDateTime': 'string',
    'None': 'null',
    'String': 'string',
    'HashMap<String, String>': '{ [index in string]: string }',
}

def monta_struct(conteudo: str, structs_mesmo_arquivo = {}):
    nome = conteudo[:conteudo.find('\n')].replace('struct ', '').replace(' {', '')
    campos = {}

    list_campos = conteudo[conteudo.find('\n'):].replace('pub ', 'PUB_').replace(' ', '').replace(',', '').replace('}', '').split()
    for campo in list_campos:
        remover_pub = campo.startswith('PUB_')

        if campo.startswith('#'):
            continue

        n, t = campo.split(':', 1)

        eh_lista = False

        if remover_pub:
            n = n[4:]

        if t.startswith('Option<'):
            n += '?'
            t = t[len('Option<'):-1]

        if t.startswith('Vec<'):
            eh_lista = True
            t = t[len('Vec<'):-1]

        if t in map_tipos.keys():
            campos[n] = map_tipos[t]

            if eh_lista:
                campos[n] = '{ ' + ', '.join([f'{k}: {v}' for k, v in campos[n].items()]) + ' }[]'
        elif t in structs_mesmo_arquivo.keys():
            campos[n] = structs_mesmo_arquivo[t]

            if eh_lista:
                campos[n] = '{ ' + ', '.join([f'{k}: {v}' for k, v in campos[n].items()]) + ' }[]'
        else:
            campos[n] = map_tipos[t]

    return nome, campos


def monta_route(structs: dict, conteudo: str):
    rota = {
        'url': None,
        'tipo': None,
        'fn': None,
        'res_type': None
    }
    url_e_tipo_req = conteudo.split('\n')[1]

    rota['res_type'] =  conteudo[len('// ResType: '):conteudo.find('\n')]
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

            forma_envio_parametro = 'body'
            if parametro.find('web::Path') != -1:
                forma_envio_parametro = 'route'
            elif parametro.find('web::Query') != -1:
                forma_envio_parametro = parametro.split(':')[0]
            elif parametro.find('actix_web_pagination::Pagination') != -1:
                forma_envio_parametro = parametro.split(':')[0]
                tipo_parametro = {'page': 'number'}

            rota['params'][forma_envio_parametro] = tipo_parametro

    return rota


def monta_campos_data_res_req(struct: dict | str):
    if type(struct) == str:
        return struct

    campos = []
    for parametro_res_nome, parametro_res_tipo in struct.items():
        if type(parametro_res_tipo) == dict:
            parametro_res_tipo = monta_campos_data_res_req(parametro_res_tipo)

        campos.append(f'{parametro_res_nome}: {parametro_res_tipo}')

    return '{ ' + ', '.join(campos) + ' }'


def monta_req_type_parametros(rota, tipo_param_req_res):
    req_type = ''
    parametros = []
    if 'params' in rota:
        if 'route' in rota['params']:
            for parametro_nome, parametro_tipo in rota['params']['route'].items():
                parametros.append(f'{parametro_nome}: {parametro_tipo}')
            del rota['params']['route']

        if 'body' in rota['params']:
            campos = []

            req_type += 'export type ' + tipo_param_req_res + 'Req = { '

            for parametro_body_nome, parametro_body_tipo in rota['params']['body'].items():
                campos.append(f'{parametro_body_nome}: {parametro_body_tipo}')

            req_type += ', '.join(campos)
            req_type += ' }\n'
            del rota['params']['body']

            parametros.append('body: ' + tipo_param_req_res + 'Req')

        for nome_var in rota['params']:
            campos = []

            complemento_req_type = nome_var.title()

            req_type += 'export type ' + tipo_param_req_res + complemento_req_type+' = { '

            for parametro_dinamico_nome, parametro_dinamico_tipo in rota['params'][nome_var].items():
                campos.append(f'{parametro_dinamico_nome}: {parametro_dinamico_tipo}')

            req_type += ', '.join(campos)
            req_type += ' }\n'

            parametros.append(nome_var + ': ' + tipo_param_req_res + complemento_req_type)

    return [req_type, parametros]


def camel_case(s):
    s = s.replace('_', ' ').title().replace(' ', '')
    return ''.join([s[0].lower(), s[1:]])


def monta_arquivo(nome_arquivo, rotas, structs: dict):
    request_functions = []
    exports = []

    arquivo_final = ''

    for rota in rotas:
        aux_funcao = nome_arquivo + '_' + rota['fn']
        tipo_param_req_res = aux_funcao.replace("_", " ").title().replace(" ", "")

        req_type, parametros = monta_req_type_parametros(rota, tipo_param_req_res)
        arquivo_final += req_type

        funcoes = [[camel_case(aux_funcao), camel_case(rota['tipo'] + '_data')]]
        if rota['tipo'] == 'get':
            funcoes.append([camel_case('use_' + aux_funcao), camel_case('use_' + rota['tipo'] + '_data')])

        res_type = rota['res_type']

        pre_data_res = ''
        pos_data_res = ''
        if res_type.startswith('PaginateData<'):
            res_type = res_type[13:-1]

            pre_data_res = '{ dados: '

            if res_type.startswith('Vec<'):
                res_type = res_type[4:-1]
                pos_data_res += '[]'

            pos_data_res += ', total_registros: number }'
        elif res_type.startswith('Vec<'):
            res_type = res_type[4:-1]
            pos_data_res += '[]'

        data_res = monta_campos_data_res_req(structs[res_type])

        arquivo_final += 'export type ' + tipo_param_req_res + 'Res = ' + pre_data_res + data_res + pos_data_res + '\n\n'

        eh_async = 'async '
        for nome_funcao, funcao_request in funcoes:
            exports.append(nome_funcao)
            request_functions.append(funcao_request)

            funcao = 'const ' + nome_funcao + ' = ' + eh_async + '('
            funcao += ', '.join(parametros) + ') => ' + funcao_request + '<' + tipo_param_req_res + 'Res>(`' + rota['url'].replace('{', '${') + '`'
            funcao += ', body' if funcao.find('body: ') != -1 else ''
            funcao += ', pagination' if funcao.find('pagination: ') != -1 else ''

            # Se tem filtro mas não tem paginação
            if funcao.find('pagination: ') == -1 and funcao.find('filtros: ') != -1:
                funcao += ', undefined, filtros'
                funcao = funcao.replace('filtros: ', 'filtros?: ')

            funcao += ', filtros' if funcao.find('filtros: ') != -1 else ''

            funcao += ')'

            arquivo_final += funcao + '\n'
            eh_async = ''

        arquivo_final += '\n'

    if not len(arquivo_final):
        return False

    return 'import { ' + ', '.join(sorted(set(request_functions))) + ' } from "lib/request"\n\n' \
        + arquivo_final \
        + 'export { ' + ', '.join(exports) + ' }'


arquivos_ts = os.listdir(caminho_base_arquivos_api_ts)
for arquivo_ts in arquivos_ts:
    if not arquivo_ts.endswith('.py'):
        os.remove(caminho_base_arquivos_api_ts + arquivo_ts)

for arquivo_data in arquivos_struct:
    with open(arquivo_data) as arquivo:
        conteudo = arquivo.read()

        string_structs = re.findall(r'struct\ \w+\ *\{[\s\S]*?\}', conteudo)
        for string_struct in string_structs:
            nome, campos = monta_struct(string_struct)
            map_tipos[nome] = campos

for arquivo_api in arquivos_api:
    if arquivo_api == 'mod.rs':
        continue

    structs = {'pagination:actix_web_pagination::Paginatio': '{ page: number }'}
    routes = []

    with open(caminho_base_arquivos_api_rust + arquivo_api) as arquivo:
        conteudo = arquivo.read()

        structs_mesmo_arquivo = {}

        string_structs = re.findall(r'struct\ \w+\ *\{[\s\S]*?\}', conteudo)
        for string_struct in string_structs:
            nome, campos = monta_struct(string_struct, structs_mesmo_arquivo)

            structs[nome] = campos
            structs_mesmo_arquivo[nome] = campos

        string_routes = re.findall(r'(\/\/\ ResType:[\s\S]*? {)', conteudo)
        for string_route in string_routes:
            routes.append(monta_route(structs, string_route))

    arquivo_final = monta_arquivo(arquivo_api.replace('.rs', ''), routes, map_tipos)
    if not arquivo_final:
        continue

    with open(caminho_base_arquivos_api_ts + arquivo_api.replace('rs', 'ts'), 'w') as arquivo:
        arquivo.write(arquivo_final)
