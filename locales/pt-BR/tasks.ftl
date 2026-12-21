# Picacho in Brazilian Portuguese: a community translation of locales/en/tasks.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

manage-tasks-no-subject = (Sem assunto)
manage-tasks-from-email = De { $from }, { $when }
manage-tasks-microsoft-to-do = Microsoft To Do ({ $email })
manage-tasks-google-tasks = Google Tasks ({ $email })
manage-tasks-only-outlook-and-google = Somente contas Outlook que usam o Microsoft Graph e contas Google têm um serviço de tarefas para adicionar.
manage-tasks-this-account-keeps-only-tasks = Esta conta guarda somente tarefas.
manage-tasks-not-a-task-list = Essa não é uma das listas de tarefas desta conta.
manage-tasks-the-service-didnt-say-which-task = O serviço de tarefas não informou qual tarefa criou.
manage-tasks-exchange-tasks = Tarefas do Exchange ({ $email })
manage-tasks-only-tasks-go-in-a-task-list = Somente tarefas vão em uma lista de tarefas.
manage-tasks-give-the-list-a-name = Dê um nome à lista.
manage-tasks-that-list-name-cant-be-used = O nome de uma lista é uma linha de no máximo 255 caracteres.
manage-tasks-this-list-doesnt-repeat-tasks = As tarefas desta lista não podem se repetir.

manage-tasks-repeat-needs-due = Dê uma data de vencimento à tarefa para repeti-la.
manage-tasks-this-account-cant-make-task-lists = Nenhum dos seus serviços de tarefas permite que o Picacho crie listas de tarefas. O Exchange, servidores JMAP que guardam tarefas, o Microsoft To Do e o Google Tasks permitem.
manage-tasks-this-list-cant-be-changed = Esta lista não pode ser renomeada nem excluída aqui: é uma lista do próprio serviço, ou o serviço não deixa o Picacho alterar suas listas.
manage-tasks-the-service-didnt-say-which-list = O serviço de tarefas não informou qual lista criou.

tasks-today = Hoje
tasks-upcoming = Próximas
tasks-overdue = Atrasadas
tasks-all = Todas
tasks-completed = Concluídas
tasks-no-due-date = Sem data de vencimento
tasks-priority = Prioridade
tasks-priority-none = Nenhuma
tasks-priority-low = Baixa
tasks-priority-medium = Média
tasks-priority-high = Alta
tasks-add-a-task = Adicionar uma tarefa
tasks-due-placeholder = Vencimento: 24/11/2026, 2026-11-24 17:00 ou “amanhã 17h”
tasks-title = Tarefa
tasks-due = Vencimento
tasks-notes = Notas
tasks-tags = Etiquetas
tasks-lists = Listas
tasks-list = Lista
tasks-write-the-due-date = Escreva a data de vencimento como 2026-11-24 ou 2026-11-24 17:00, ou em palavras (“amanhã 17h”).
tasks-deleted = Tarefa excluída
tasks-done = Tarefa concluída
tasks-opened-again = “{ $summary }” está para fazer de novo
tasks-history-cleared = O histórico de concluídas foi limpo
tasks-read = { $n ->
    [one] Uma tarefa a fazer
   *[other] { $n } tarefas a fazer
}
tasks-read-from = { $n ->
    [one] Uma tarefa a fazer de { $email }
   *[other] { $n } tarefas a fazer de { $email }
}
tasks-service-removed = Serviço de tarefas removido
tasks-set-up-a-task-list-first = Configure primeiro um lugar para guardar tarefas: um servidor de agenda em Ajustes → Agenda, ou o Microsoft To Do, o Google Tasks ou as tarefas de uma conta Exchange em Tarefas.
tasks-added-to-tasks = “{ $summary }” adicionada às tarefas
tasks-reading = Lendo…
tasks-read-now = Ler agora
tasks-new-task = Nova tarefa
tasks-new-subtask = Nova subtarefa de “{ $parent }”
tasks-add = Adicionar
tasks-all-lists = Todas as listas
tasks-unnamed-list = Tarefas
tasks-make-default-list = Novas tarefas vão para esta lista
tasks-no-task-lists = Nenhum lugar guarda tarefas ainda. Conecte um servidor de agenda que guarde tarefas em Ajustes → Agenda, ou adicione abaixo o Microsoft To Do, o Google Tasks ou as tarefas de uma conta Exchange.
tasks-nothing-today = Nada vence hoje.
tasks-nothing-upcoming = Nada por vir.
tasks-nothing-overdue = Nada atrasado.
tasks-nothing-to-do = Nada a fazer.
tasks-nothing-done = Nenhuma tarefa foi concluída aqui recentemente.
tasks-mark-done = Marcar “{ $summary }” como concluída
tasks-open-email = Abrir e-mail
tasks-open-link = Abrir link
tasks-open-linked-email = Abrir o e-mail a partir do qual esta tarefa foi criada
tasks-add-subtask = Subtarefa
tasks-done-on-in = Concluída { $when } · { $list }
tasks-done-on = Concluída { $when }
tasks-reopen = Fazer de novo
tasks-clear-history = Limpar o histórico de concluídas
tasks-task-services = Serviços de tarefas
tasks-service-read = As tarefas a fazer são lidas dele. Última leitura: { $synced }.
tasks-google-tasks-caption = Google Tasks, com o login desta conta. O Google pede uma vez acesso às suas tarefas.
tasks-microsoft-to-do-caption = Microsoft To Do, com o login desta conta. A Microsoft pede uma vez acesso às suas tarefas.
tasks-add-google-tasks = Adicionar Google Tasks
tasks-add-microsoft-to-do = Adicionar Microsoft To Do
tasks-exchange-tasks-caption = As tarefas do Exchange, com o login desta conta: a pasta Tarefas e as pastas de tarefas dentro dela, inclusive tarefas recorrentes.
tasks-add-exchange-tasks = Adicionar tarefas do Exchange
tasks-repeat = Repetir
tasks-repeat-never = Nunca
tasks-repeat-daily = Diariamente
tasks-repeat-weekly = Semanalmente
tasks-repeat-monthly = Mensalmente
tasks-repeat-yearly = Anualmente
tasks-repeats = Repete
tasks-new-list = Nova lista
tasks-rename-list = Renomear lista
tasks-delete-list = Excluir lista
tasks-list-name = Nome da lista
tasks-list-made = Lista “{ $name }” criada
tasks-list-renamed = Lista “{ $name }” renomeada
tasks-list-deleted = Lista excluída
tasks-delete-list-title = Excluir lista
tasks-delete-list-body = “{ $name }” e as tarefas dela serão excluídas no serviço em que está guardada. O Exchange as guarda em Itens excluídos.

tasks-add-to-tasks = Adicionar às tarefas
tasks-add-to-tasks-button = @Adicionar às tarefas
tasks-add-selection-to-tasks = Adicionar seleção às tarefas

sync-todo-steps-have-no-steps = O Microsoft To Do guarda etapas somente dentro de tarefas, não dentro de outras etapas.

sync-ews-tasks-exchange-cant-repeat-so = O Exchange não consegue repetir uma tarefa dessa forma. Ele repete tarefas diariamente, semanalmente em dias escolhidos, mensalmente ou anualmente em um dia do mês ou dia da semana (“a segunda terça-feira”), até uma data ou por um número de vezes.
sync-ews-tasks-a-repeating-task-needs-a-due-date = Uma tarefa recorrente precisa de uma data de vencimento.
sync-ews-tasks-exchange-has-no-tasks-folder = O Exchange não informou onde esta caixa de correio guarda as tarefas.
sync-ews-tasks-exchange-didnt-say-which-folder = O Exchange não informou qual pasta criou.

tasks-status = Status
tasks-status-not-started = Não iniciada
tasks-status-in-progress = Em andamento
tasks-status-waiting = Aguardando
tasks-status-failed = Falhou
tasks-estimate-minutes = ~{ $minutes } min
tasks-estimate-hours = ~{ $hours } h
tasks-estimate-hours-minutes = ~{ $hours } h { $minutes } min
tasks-estimate = Duração estimada
tasks-estimate-none = Nenhuma
tasks-layout = Mostrar as tarefas como
tasks-layout-list = Lista
tasks-layout-board = Quadro
tasks-board-group-by = Agrupar por
tasks-board-by-status = Status
tasks-board-no-priority = Sem prioridade
tasks-board-drop-here = Solte tarefas aqui
tasks-board-nothing-here = Nenhuma tarefa
tasks-board-show-all = Mostrar todas as { $n }
tasks-board-column = { $column }, { $n ->
    [one] uma tarefa
   *[other] { $n } tarefas
}
tasks-board-card-done = { $summary }, concluída
tasks-subtask-of = Subtarefa de { $parent }
tasks-subtasks = { $n ->
    [one] Uma subtarefa
   *[other] { $n } subtarefas
}
tasks-move-task = Mover “{ $summary }”
tasks-moved = “{ $summary }” movida para { $column }
tasks-put-back = “{ $summary }” voltou para onde estava
tasks-board-still-saving = As últimas tarefas movidas ainda estão sendo salvas. Mova esta de novo em instantes.

tasks-extract-action-items = Extrair itens de ação
tasks-added-action-items = { $count ->
    [one] Um item de ação adicionado às Tarefas
   *[other] { $count } itens de ação adicionados às Tarefas
}
tasks-added-action-items-but = { $count ->
    [one] Um item de ação adicionado às Tarefas; o restante não pôde ser adicionado: { $error }
   *[other] { $count } itens de ação adicionados às Tarefas; o restante não pôde ser adicionado: { $error }
}
tasks-action-items-already-tasks = Os itens de ação desta conversa já estão nas Tarefas
tasks-no-action-items-found = Nenhum prazo ou item de ação encontrado nesta conversa
tasks-action-items-encrypted = Nenhum item de ação encontrado; as mensagens criptografadas foram deixadas de fora, para que o conteúdo delas fique fora das suas tarefas
tasks-action-items-removed = { $count ->
    [one] Tarefa removida
   *[other] { $count } tarefas removidas
}

tasks-reading-action-items = Lendo esta conversa em busca de itens de ação…

manage-tasks-this-list-isnt-shared-from-here = Esta lista não é compartilhada daqui.
