# A linha de comando `vigia`.
cli.usage = Uso: vigia [--db CAMINHO] [--json] <comando>\n\n  list [texto] [--status expired|soon|upcoming|ok|undated] [--owner NOME] [--owner-kind vehicle] [--category ID] [--all]\n  due [--days 30]              o que vence nos próximos N dias (e o que já venceu)\n  show <id>                    detalhes, histórico de renovações e anexos\n  add "Passaporte @Ana 12/05/2031"   ou  add --kind passport --name … --expires …\n  edit <id> [--name … --expires … --owner … --owner-kind company --also-owner … --remove-owner … --host … --lead "90,30,7" --business-days prev:co|next|none …]\n  renew <id> [--expires DATA] [--cost N] [--note TEXTO]\n  delete <id>\n  check <id> | --all           verifica domínios (RDAP) e certificados (TLS) pela rede\n  export csv|ics [ARQUIVO]     import ARQUIVO.csv     backup ARQUIVO.zip\n  entities [--kind vehicle]    pessoas, veículos, empresas, imóveis, animais, digital\n  entity <id|nome> [--name … --kind … --ident PLACA/CNPJ --detail … --year … --country …] [--delete]\n  relate <de> <para> [--role owner|member|manager|family|uses|other] [--remove]\n  holidays [--country co,us,us-wy,es,mx,br,ca] [--year 2026]   feriados\n  templates [--kind vehicle]   lembretes sugeridos por tipo de dono (seguro obrigatório, vacinas, declarações…)\n  kinds                        tipos e seus lembretes padrão\n  today                        publica o que vence na visão Hoje do Otherwise Hub\n  sync                         sincroniza pessoas, veículos, empresas… com o registro compartilhado (se ativo)\n  mcp [--allow-writes | --propose PASTA]   servidor MCP por stdin/stdout (somente leitura; --propose deixa as mudanças como propostas para o app)\n  path                         o banco de dados em uso\n\nDatas: 2031-05-12, 12/05/2031, 12 mai 2031, "em 3 meses". O banco de dados é o do aplicativo (ou VIGIA_DB, ou --db).
cli.days_left.one = falta 1 dia
cli.days_left.other = faltam {n} dias
cli.days_ago.one = venceu há 1 dia
cli.days_ago.other = venceu há {n} dias
cli.list.empty = Nenhum item.
cli.due.none.one = Nada vence no próximo dia.
cli.due.none.other = Nada vence nos próximos {n} dias.
cli.show.renewed = Renovado em {on} → {to}
cli.add.done = Adicionado: {line}
cli.renew.done = {name}: renovado até {date}
cli.delete.done = Excluído: {name}
cli.export.done = Gravado {file}
cli.import.done.one = Importado 1 item.
cli.import.done.other = Importados {n} itens.
cli.backup.done.one = Backup gravado em {file} (1 anexo).
cli.backup.done.other = Backup gravado em {file} ({n} anexos).

# errors
cli.err.needs_value = --{option} precisa de um valor.
cli.err.bad_date = Não entendi a data “{value}”.
cli.err.bad_number = “{value}” não é um número.
cli.err.bad_recurrence = Recorrência desconhecida “{value}” (none, every:1y, every:6m, wyoming:3, yearly:03-31).
cli.err.bad_kind = Tipo desconhecido “{value}”. Veja `vigia kinds`.
cli.err.bad_category = Categoria desconhecida “{value}”.
cli.err.bad_status = Estado desconhecido “{value}” (expired, soon, upcoming, ok, undated).
cli.err.needs_id = Falta o id do item (veja `vigia list`).
cli.err.no_data_dir = Pasta de dados não encontrada; use --db.
cli.err.add_usage = Uso: vigia add "Passaporte @Ana 12/05/2031" ou vigia add --kind passport --name … --expires …
cli.err.export_usage = Uso: vigia export csv|ics [ARQUIVO]
cli.err.import_usage = Uso: vigia import ARQUIVO.csv
cli.err.backup_usage = Uso: vigia backup ARQUIVO.zip
cli.err.unknown = Comando desconhecido “{cmd}”. Tente `vigia help`.
cli.err.bad_entity_kind = Tipo de dono desconhecido "{value}" (person, vehicle, company, property, pet, digital, other).
cli.err.needs_entity = Qual? Informe um id ou um nome.
cli.err.no_entity = Não há nada chamado "{value}".
cli.entities.empty = Ainda não há pessoas, veículos nem empresas.
cli.relate.done = {from} → {to} ({role})
cli.relate.removed = {from} e {to} não estão mais relacionados.
cli.entity.items.one = 1 item
cli.entity.items.other = {n} itens
cli.err.bad_business_days = Regra de dias úteis desconhecida "{value}" (prev, next, prev:co, next:us-wy, none).
cli.err.bad_country = Calendário de feriados desconhecido "{value}" (co, us, us-wy, es, mx, br, ca).

# Otherwise Apps: Today view and shared registry
cli.today.done.one = 1 evento publicado na visão Hoje do Otherwise Hub.
cli.today.done.other = {n} eventos publicados na visão Hoje do Otherwise Hub.
cli.today.off = A visão Hoje está desativada (Ajustes do Vigía).
cli.sync.off = O registro compartilhado está desativado. Ative-o no Otherwise Hub.
cli.sync.done = Registro compartilhado: {pushed} enviados, {pulled} recebidos, {created} novos.

# trabalhos em segundo plano (Otherwise Helper)
cli.bg.reminders_label = Lembretes de vencimentos
cli.bg.checks_label = Verificação de domínios e certificados
cli.bg.unknown_job = Trabalho em segundo plano desconhecido
cli.bg.app_open = o Vigía está aberto e faz isso sozinho
cli.bg.elsewhere = o banco de dados está aberto em {host}
cli.bg.failed = não foi possível executar: {error}
cli.bg.no_reminders = nenhum lembrete pendente
cli.bg.reminded.one = {n} lembrete enviado
cli.bg.reminded.other = {n} lembretes enviados
cli.bg.down = {item}: a verificação falhou
cli.bg.recovered = {item} voltou a responder
cli.bg.renewed = {item} renovado até {date}
cli.bg.failing.one = {n} verificação falhando
cli.bg.failing.other = {n} verificações falhando
cli.bg.all_ok = todas as verificações OK
cli.err.needs_template = Falta o modelo (veja `vigia templates`).
cli.err.bad_template = Modelo desconhecido “{value}”. Veja `vigia templates`.
cli.err.needs_owner = De qual? Indique o dono ({kind}).
