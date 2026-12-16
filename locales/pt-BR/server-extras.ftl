# Picacho in Brazilian Portuguese: a community translation of locales/en/server-extras.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

server-extras-show = Mostrar

server-extras-save = Salvar

server-extras-remove = Remover

server-extras-cancel = Cancelar

server-extras-edit = Editar

server-extras-check = Verificar

server-extras-folder-notes = Notas de pastas

server-extras-folder-notes-caption = Notas que o servidor guarda nas pastas desta conta, escritas aqui ou em outros apps de e-mail.

server-extras-no-folder-has-a-note = Nenhuma pasta tem nota.

server-extras-junk-filter = Filtro para e-mails movidos para Spam

server-extras-junk-filter-caption = Um filtro no servidor (pelo nome) executado sempre que um e-mail é movido para Spam, como um que ensina o filtro de spam do servidor.

server-extras-junk-filter-now = O servidor executa “{ $script }” sempre que um e-mail é movido para Spam.

server-extras-filter-name = Nome do filtro

server-extras-write-the-filters-name = Escreva primeiro o nome do filtro.

server-extras-junk-filter-saved = O filtro agora é executado nos e-mails movidos para Spam.

server-extras-junk-filter-removed = Nenhum filtro é executado agora nos e-mails movidos para Spam.

server-extras-saved-searches-on-the-server = Buscas salvas no servidor

server-extras-saved-searches-caption = Buscas mantidas no servidor desta conta, onde outros apps de e-mail também as encontram: copie suas buscas salvas para lá e execute uma em uma pasta pelo menu de filtro da lista de mensagens.

server-extras-copy-to-server = Copiar para o servidor

server-extras-copied-searches = { $n ->
        [one] 1 busca copiada para o servidor.
       *[other] { $n } buscas copiadas para o servidor.
    }

server-extras-mail-waiting-at-a-relay = E-mails aguardando em um relay

server-extras-relay-caption = Para um domínio cujo servidor de e-mail próprio nem sempre está conectado: seus e-mails aguardam no servidor de saída desta conta. Escreva os domínios, separados por vírgulas.

server-extras-relay-domains-now = Os e-mails de { $domains } aguardam no servidor de saída desta conta.

server-extras-relay-domains-saved = Domínios do relay salvos.

server-extras-ask-to-send-it = Pedir para enviar

server-extras-take-it-now = Receber agora

server-extras-the-relay-is-sending-it = O relay está enviando os e-mails que aguardavam.

server-extras-took-relayed-mail = { $n ->
        [0] Nenhum e-mail estava aguardando.
        [one] 1 mensagem recebida na caixa de entrada.
       *[other] { $n } mensagens recebidas na caixa de entrada.
    }

server-extras-add-note = Adicionar nota

server-extras-note = Nota

server-extras-the-server-kept-no-note = O servidor não guardou a nota.

server-extras-read-again = Ler novamente

server-extras-no-searches-are-kept-on-the-server = Nenhuma busca é mantida ainda no servidor desta conta.

server-extras-kept-search-in-menu = No servidor: { $name }

server-extras-shared-search-in-menu = Compartilhada no servidor: { $name }

server-extras-shared-with-everyone = Compartilhada com todos

server-extras-the-server-kept-the-search = O servidor não removeu a busca.

server-extras-search-removed-from-the-server = “{ $name }” removida do servidor.

server-extras-domain-health-for = Saúde do domínio { $domain }
server-extras-domain-health-caption = Verifica os registros DNS que permitem a outros servidores de e-mail confiar nos e-mails do seu domínio e entregar a ele com segurança: SPF, DKIM, DMARC, MX, MTA-STS, DANE, TLS-RPT, BIMI e seu diretório de chaves na web (WKD).
server-extras-health-check = Verificação
server-extras-health-result = Resultado
server-extras-health-details = Detalhes
server-extras-health-good = Bom
server-extras-health-weak = Poderia ser mais forte
server-extras-health-bad = Precisa de atenção
server-extras-health-absent = Não configurado
server-extras-health-unknown = Não foi possível verificar

server-extras-links-to-your-mail = Links para seus e-mails

server-extras-links-caption = Links que o servidor criou para que outros servidores leiam suas mensagens, por exemplo ao enviar anexos grandes. Revogar encerra todos.

server-extras-revoke-links = Revogar links

server-extras-links-revoked = Todos os links para seus e-mails foram revogados.

server-extras-storage-limits = Limites de armazenamento

server-extras-storage-limits-caption = Quanto e-mail o servidor guarda para esta conta. Digite um novo limite em MB, ou deixe vazio para não ter nenhum.

server-extras-no-storage-limits = O servidor não tem limites de armazenamento para esta conta.

server-extras-whole-account = Conta inteira

server-extras-storage-limit-now = { $used } de { $limit }

server-extras-no-storage-limit = Sem limite

server-extras-set-limit = Definir limite

server-extras-write-a-limit-in-mb = Digite o limite como um número inteiro de MB.

server-extras-storage-limit-set = Limite de armazenamento alterado.
