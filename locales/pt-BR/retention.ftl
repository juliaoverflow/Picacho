# Picacho in Brazilian Portuguese: a community translation of locales/en/retention.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

retention-archive-single = Uma pasta

retention-archive-yearly = Por ano

retention-archive-monthly = Por mês

retention-disposal-trash = Mover para a lixeira

retention-disposal-delete = Excluir permanentemente

retention-no-date = Nenhuma pasta com data para esta mensagem.

retention-folder-not-made = O servidor não criou a pasta { $name }.

retention-not-for-this-mailbox = Não é possível definir regras de limpeza para esta caixa de correio.

retention-archiving = Arquivamento

retention-file-archived-mail = Organizar e-mails arquivados

retention-file-archived-mail-caption = Por ano ou mês, em pastas dentro da pasta Arquivo (Arquivo/2026/2026-11), ou em Arquivos onde a pasta Arquivo não aceita pastas, como a do Gmail.

retention-on-closing = Ao fechar o Picacho

retention-on-closing-caption = Esvaziadas ao fechar a janela, aguardando no máximo { $seconds } segundos. O que não terminar até lá espera a próxima vez.

retention-empty-trash-of = Esvaziar a lixeira de { $account }

retention-empty-spam-of = Esvaziar o spam de { $account }

retention-cleanup = Limpeza de pastas

retention-cleanup-caption = As regras removem e-mails antigos de uma pasta a cada poucas horas, pedindo todos ao servidor, e não só os que estão aqui. Para outras pastas, escolha Regra de limpeza… no menu da pasta na barra lateral.

retention-cleanup-rule = Regra de limpeza…

retention-rule-title = { $mailbox } · { $account }

retention-edit = Editar

retention-remove = Remover

retention-add-rule-for = Adicionar uma regra para { $account }

retention-clean-up-now = Limpar agora

retention-cleaning-up = Limpando…

retention-editing = Regra de limpeza para { $mailbox } · { $account }

retention-older-than = Remover e-mails com mais de

retention-keep-newest = Manter somente os mais recentes

retention-never = Nunca

retention-keep-all = Todos

retention-days = { $count ->
    [one] 1 dia
   *[other] { $count } dias
}

retention-years = { $count ->
    [one] 1 ano
   *[other] { $count } anos
}

retention-removed-mail = E-mails removidos

retention-delete-caption = Excluídos permanentemente no servidor: não é possível desfazer.

retention-deleted-for-good-here = Os e-mails removidos daqui são excluídos permanentemente.

retention-spare-starred = Nunca remover e-mails com estrela

retention-spare-unread = Nunca remover e-mails não lidos

retention-removes-nothing = Esta regra não remove nada: salvá-la remove a regra da pasta.

retention-save = Salvar regra

retention-cancel = Cancelar

retention-too-many-rules = Você pode ter até { $count } regras de limpeza.

retention-summary-older = Com mais de { $days ->
    [one] 1 dia
   *[other] { $days } dias
}

retention-summary-keep = Mantém os { $shown } mais recentes

retention-summary-deleted = excluídos permanentemente

retention-summary-trashed = movidos para a lixeira

retention-summary-spares-starred = poupa os com estrela

retention-summary-spares-unread = poupa os não lidos

retention-not-run-yet = Ainda não foi executada.

retention-last-run = Última execução { $when }: { $count ->
    [0] nada a remover.
    [one] 1 mensagem removida.
   *[other] { $shown } mensagens removidas.
}

retention-last-failed = Última execução { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] Nada a limpar.
    [one] 1 mensagem removida.
   *[other] { $shown } mensagens removidas.
}

retention-some-failed = { $count ->
    [one] Uma regra de limpeza não pôde ser executada. O status dela explica o motivo.
   *[other] { $count } regras de limpeza não puderam ser executadas. O status delas explica o motivo.
}
