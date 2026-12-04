# Picacho in Brazilian Portuguese: a community translation of locales/en/attachments.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

attachments-attachments = Anexos

attachments-browse-attachments = Ver anexos

attachments-search = Buscar nomes, remetentes e conteúdo

attachments-all-accounts = Todas as contas

attachments-every-mailbox = Todas as caixas de correio

attachments-with-person = Com { $person }

attachments-all-kinds = Todos

attachments-kind-images = Imagens

attachments-kind-pdfs = PDFs

attachments-kind-documents = Documentos

attachments-kind-spreadsheets = Planilhas

attachments-kind-presentations = Apresentações

attachments-kind-archives = Arquivos compactados

attachments-kind-audio = Áudio

attachments-kind-video = Vídeo

attachments-kind-calendar = Convites e cartões

attachments-kind-emails = E-mails

attachments-kind-other = Outros

attachments-newest-first = Mais recentes primeiro

attachments-oldest-first = Mais antigos primeiro

attachments-largest-first = Maiores primeiro

attachments-by-name = Por nome

attachments-loading = Carregando…

attachments-loading-preview = Carregando pré-visualização…

attachments-count = { $count ->
        [one] { $shown } anexo · { $size }
       *[other] { $shown } anexos · { $size }
    }

attachments-unlisted = { $count ->
        [one] Mais { $shown } mensagem tem anexos que serão listados depois de baixada.
       *[other] Mais { $shown } mensagens têm anexos que serão listados depois de baixadas.
    }

attachments-none = Nenhum anexo aqui

attachments-none-match = Nenhum anexo corresponde

attachments-pick = Selecionar

attachments-pick-all = Selecionar tudo

attachments-pick-none = Limpar seleção

attachments-picked = { $count ->
        [one] { $shown } selecionado
       *[other] { $shown } selecionados
    }

attachments-save-picked = Salvar na pasta…

attachments-saving-short = Salvando…

attachments-save-here = Salvar aqui

attachments-delete-picked = Excluir das mensagens…

attachments-deleting-short = Excluindo…

attachments-delete-picked-title = { $count ->
        [one] Excluir { $shown } anexo da mensagem?
       *[other] Excluir { $shown } anexos das mensagens?
    }

attachments-delete-picked-body = { $count ->
        [one] { $size } será removido permanentemente de { $shown } mensagem, também no servidor, deixando uma breve nota no lugar de cada anexo. Isto não pode ser desfeito, então salve antes tudo o que quiser manter.
       *[other] { $size } serão removidos permanentemente de { $shown } mensagens, também no servidor, deixando uma breve nota no lugar de cada anexo. Isto não pode ser desfeito, então salve antes tudo o que quiser manter.
    }

attachments-delete-picked-button = Excluir

attachments-deleted-some = { $count ->
        [one] Não foi possível excluir os anexos de { $shown } mensagem. “{ $subject }”: { $e }
       *[other] Não foi possível excluir os anexos de { $shown } mensagens. “{ $subject }”: { $e }
    }

attachments-saving = { $count ->
        [one] Salvando { $shown } anexo…
       *[other] Salvando { $shown } anexos…
    }

attachments-saved = { $count ->
        [one] { $shown } anexo salvo
       *[other] { $shown } anexos salvos
    }

attachments-saved-some = { $count ->
        [one] { $saved } de { $shown } anexo salvo. Não foi possível salvar { $name }: { $e }
       *[other] { $saved } de { $shown } anexos salvos. Não foi possível salvar { $name }: { $e }
    }

attachments-show-message = Mostrar mensagem

attachments-preview = Pré-visualizar

attachments-close-preview = @Fechar pré-visualização

attachments-no-preview = Sem pré-visualização para este tipo de arquivo
