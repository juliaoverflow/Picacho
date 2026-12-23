# Picacho in Brazilian Portuguese: a community translation of locales/en/compose-rules.ftl
# (see that file for each message's comments). Messages missing here
# show in English. Translated on Weblate: see docs/TRANSLATING.md.

compose-rules-method-any = OpenPGP ou S/MIME

compose-rules-applies-internal = Dentro da organização

compose-rules-applies-external = Fora da organização

compose-rules-applies-everyone = Todos

compose-rules-and-more = { $names } e mais { $more }

compose-rules-no-own-openpgp-key = você não tem uma chave OpenPGP própria (Ajustes → Criptografia)

compose-rules-key-missing = { $address } não tem uma chave OpenPGP aqui

compose-rules-key-expired-on = a chave OpenPGP de { $address } expirou em { $date }

compose-rules-key-expired = a chave OpenPGP de { $address } expirou

compose-rules-key-revoked = a chave OpenPGP de { $address } foi revogada

compose-rules-key-unsupported = a chave OpenPGP de { $address } usa uma criptografia que o Picacho não oferece

compose-rules-key-not-for-encryption = não é possível criptografar para a chave OpenPGP de { $address }

compose-rules-certificate-missing = { $address } não tem um certificado S/MIME aqui

compose-rules-certificate-expired-on = o certificado S/MIME de { $address } expirou em { $date }

compose-rules-certificate-expired = o certificado S/MIME de { $address } expirou

compose-rules-certificate-revoked = o certificado S/MIME de { $address } foi revogado

compose-rules-key-expires-before-sending = A chave OpenPGP de { $address } expira em { $date }, antes de esta mensagem ser enviada: ela não sairá a menos que a chave seja renovada antes.

compose-rules-certificate-expires-before-sending = O certificado S/MIME de { $address } expira em { $date }, antes de esta mensagem ser enviada: ela não sairá a menos que o certificado seja renovado antes.

compose-rules-blocked = Não enviada: a regra “{ $rule }” exige criptografia para { $who }, mas { $reasons }. Nada foi enviado sem criptografia.

compose-rules-blocked-conflict = A regra “{ $openpgp_rule }” exige OpenPGP para { $openpgp_address } e a regra “{ $smime_rule }” exige S/MIME para { $smime_address }: uma mesma mensagem não pode ser as duas coisas. Envie mensagens separadas.

composer-rules-encryption-required = A criptografia continua ativada: a regra “{ $rule }” a exige para { $who }.

composer-rules-kind-required = A regra “{ $rule }” exige criptografia { $kind }.

composer-rules-plain-doubt = A regra “{ $rule }” pede texto simples para estes destinatários, mas a mensagem está formatada.

composer-rules-looking-up-keys = Procurando as chaves OpenPGP dos destinatários…

composer-rules-cant-encrypt = A regra “{ $rule }” exige criptografia para { $who }, mas { $reasons }. Ela não pode ser enviada até lá.

composer-rules-encrypted = Criptografada com { $kind }, como a regra “{ $rule }” exige para { $who }.

composer-rules-encrypted-preferred = Criptografada, como a regra “{ $rule }” prefere.

composer-rules-prefers-encryption = A regra “{ $rule }” prefere criptografia, mas nem todos os destinatários têm uma chave ou certificado aqui.

composer-rules-formatted = Formatado (regra “{ $rule }”)

composer-rules-plain = Texto simples (regra “{ $rule }”)

composer-rules-signature = Assinatura da regra “{ $rule }”

composer-rules-no-signature = Sem assinatura (regra “{ $rule }”)

recipient-rules-title = Regras por destinatário

recipient-rules-explained = Escolha o formato, a assinatura ou a criptografia para pessoas, domínios ou remetentes específicos. Para cada destinatário decide a primeira regra que diz algo; uma mensagem para vários segue todas: texto simples se alguma regra pedir, criptografada se alguma exigir.

recipient-rules-add = Adicionar regra

recipient-rules-new-rule = Nova regra

recipient-rules-edit-rule = Editar regra

recipient-rules-name-placeholder = Nome (opcional), como Listas do kernel

recipient-rules-patterns-placeholder = Endereços e domínios, como lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = Um domínio inclui também seus subdomínios. Separe-os com vírgulas ou espaços.

recipient-rules-organization-caption = Dentro significa nos domínios da organização (Envio, acima), ou no domínio do seu endereço se não houver nenhum.

recipient-rules-everyone-caption = Com um remetente escolhido abaixo, isto dá a essa caixa de correio seus próprios padrões.

recipient-rules-applies-to = Aplica-se a

recipient-rules-applies-listed = Estes endereços e domínios

recipient-rules-from = De

recipient-rules-every-sender = Todas as caixas de correio

recipient-rules-removed-account = Uma conta removida

recipient-rules-as-usual = Como de costume

recipient-rules-format-plain = Texto simples

recipient-rules-format-formatted = Formatado

recipient-rules-signature-none = Sem assinatura

recipient-rules-signature-own = Esta assinatura

recipient-rules-signature-placeholder = A assinatura, em Markdown ou HTML

recipient-rules-encryption = Criptografia

recipient-rules-encryption-prefer = Quando possível

recipient-rules-encryption-require = Sempre

recipient-rules-encryption-prefer-caption = Criptografada sempre que a chave ou o certificado de cada destinatário estiver aqui; caso contrário, enviada como de costume.

recipient-rules-encryption-require-caption = Nunca enviada sem criptografia: enquanto a chave de um destinatário estiver faltando, expirada ou revogada, a mensagem não pode ser enviada.

recipient-rules-method = Tipo

recipient-rules-cancel = Cancelar

recipient-rules-save = Salvar regra

recipient-rules-saved = Regra “{ $name }” salva

recipient-rules-edit = @Editar regra

recipient-rules-remove = @Remover regra

recipient-rules-move-up = @Mover para cima

recipient-rules-move-down = @Mover para baixo

recipient-rules-turned-on = Regra ativada

recipient-rules-too-many = Pode haver no máximo { $most } regras

recipient-rules-not-addresses = Isto não são endereços nem domínios: { $words }

recipient-rules-needs-recipients = Adicione pelo menos um endereço ou domínio

recipient-rules-needs-signature = Escreva a assinatura que esta regra dá

recipient-rules-does-nothing = Escolha um formato, uma assinatura ou uma criptografia para esta regra

recipient-rules-effect-prefers = Criptografada com { $kind } quando possível

recipient-rules-effect-requires = Sempre criptografada com { $kind }

recipient-rules-effect-from = De { $sender }

compose-rules-revocation-unchecked = não foi possível verificar o certificado S/MIME de { $address } na lista de revogação do emissor ({ $why })

composer-rules-revocation-checked-when-sent = O certificado S/MIME de { $address } é verificado na lista de revogação do emissor no envio: a mensagem não sairá se isso não for possível.

composer-rules-revocation-unknown = Nenhuma lista de revogação aqui cobre ainda o certificado S/MIME de { $address } ({ $why }): a lista do emissor é baixada no envio.

recipient-rules-check-revocation = Só quando a revogação puder ser verificada

recipient-rules-check-revocation-caption = Com S/MIME: enviada só quando a lista de revogação atual do emissor confirmar que o certificado de cada destinatário não foi revogado.

recipient-rules-effect-revocation = Revogação verificada
