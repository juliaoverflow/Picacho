# Picacho in Brazilian Portuguese: a community translation of locales/en/storage.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

storage-title = Armazenamento

storage-caption = O que seus e-mails ocupam nos servidores e neste dispositivo, e o que limpar primeiro. Remover tira os anexos de uma mensagem, no servidor também, deixando uma nota curta no lugar de cada um; Separar os salva antes em um arquivo.

storage-refresh = Atualizar

storage-measuring = Medindo…

storage-measured = Medido em { $when }

storage-couldnt-measure = Não foi possível medir o armazenamento: { $e }

storage-mailboxes = Caixas de correio

storage-account-here = { $count ->
        [one] { $shown } mensagem aqui, { $size }
       *[other] { $shown } mensagens aqui, { $size }
    }

storage-account-attachments = { $size } em mensagens com anexos

storage-deleted-storage = { $size } disso são e-mails apagados que o servidor ainda guarda.

storage-server-folders = No servidor: { $folders }

storage-show-for = Mostrar as listas de

storage-all-accounts = Todas as contas

storage-on-this-device = Neste dispositivo

storage-device-total = O Picacho ocupa { $size } neste dispositivo

storage-database = Banco de dados de e-mail

storage-database-caption = Listas, texto e configurações, com { $size } de mensagens baixadas.

storage-database-free = { $size } disso é espaço livre que pode ser devolvido.

storage-database-free-on-quit = { $size } disso é espaço livre, devolvido quando o Picacho fecha.

storage-give-back = Devolver espaço livre

storage-giving-back = Devolvendo…

storage-space-given-back = O banco de dados de e-mail ficou { $size } menor.

storage-nothing-to-give-back = Ainda não havia espaço livre para devolver. Ele é devolvido quando o Picacho fecha.

storage-maildir = Armazenamento Maildir

storage-maildir-caption = Mensagens baixadas guardadas como arquivos, como o armazenamento Maildir de Backup e sincronização as guarda.

storage-local-folders-caption = E-mails guardados neste dispositivo, separados de qualquer conta.

storage-models-caption = Modelos para códigos de login, datas, categorias e resumos.

storage-translation-models = Modelos de tradução

storage-translation-models-caption = Os idiomas do Envoy Translate, para traduzir e-mails neste dispositivo.

storage-opened = Anexos abertos

storage-opened-caption = Cópias feitas para abrir anexos em outros apps, feitas de novo quando necessário.

storage-clear = Limpar

storage-clearing = Limpando…

storage-opened-cleared = { $size } de cópias de anexos abertos foram apagados.

storage-partials = Downloads inacabados

storage-partials-caption = Partes de mensagens grandes ainda sendo baixadas. Elas são removidas uma semana depois de pararem.

storage-manage = Gerenciar

storage-open = Abrir

storage-at-least = pelo menos { $size }

storage-top-senders = Principais remetentes

storage-senders-caption = Os e-mails de quem ocupam mais espaço, como os servidores medem.

storage-unknown-sender = Sem remetente

storage-messages = { $count ->
        [one] { $shown } mensagem
       *[other] { $shown } mensagens
    }

storage-show-mail = Mostrar e-mails

storage-largest-messages = Maiores mensagens

storage-largest-attachments = Maiores anexos

storage-strip-caption = Remover e Separar perguntam antes. A mensagem é reescrita sem os anexos e colocada de volta onde estava, com suas marcações e data, antes que a original saia.

storage-largest-local = Maiores em Pastas locais

storage-nothing-here = Nada aqui ainda.

storage-strip = Remover

storage-detach = Separar…

storage-local-detach-body = { $names } serão salvos onde você escolher a seguir e depois removidos do arquivo desta mensagem. Uma nota na mensagem dirá onde cada um foi salvo. Isso não pode ser desfeito. Se a mensagem for assinada, a assinatura também é removida.

storage-local-delete-body = { $names } serão removidos para sempre do arquivo desta mensagem, deixando uma nota curta no lugar de cada um. Isso não pode ser desfeito, então salve antes o que quiser manter. Se a mensagem for assinada, a assinatura também é removida.

storage-local-changed = O arquivo da mensagem mudou enquanto os anexos eram removidos, então nada foi removido. Tente de novo.

storage-deleted-messages = { $count ->
        [one] { $shown } mensagem no servidor está marcada como excluída.
       *[other] { $shown } mensagens no servidor estão marcadas como excluídas.
    }
