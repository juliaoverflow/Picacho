# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

compose-rules-method-any = OpenPGP или S/MIME

compose-rules-applies-internal = Внутри организации

compose-rules-applies-external = Вне организации

compose-rules-applies-everyone = Все

compose-rules-and-more = { $names } и ещё { $more }

compose-rules-no-own-openpgp-key = у вас нет собственного ключа OpenPGP (Настройки → Шифрование)

compose-rules-key-missing = здесь нет ключа OpenPGP для { $address }

compose-rules-key-expired-on = срок действия ключа OpenPGP для { $address } истёк { $date }

compose-rules-key-expired = срок действия ключа OpenPGP для { $address } истёк

compose-rules-key-revoked = ключ OpenPGP для { $address } отозван

compose-rules-key-unsupported = ключ OpenPGP для { $address } использует шифрование, которое Picacho не поддерживает

compose-rules-key-not-for-encryption = ключ OpenPGP для { $address } не подходит для шифрования

compose-rules-certificate-missing = здесь нет сертификата S/MIME для { $address }

compose-rules-certificate-expired-on = срок действия сертификата S/MIME для { $address } истёк { $date }

compose-rules-certificate-expired = срок действия сертификата S/MIME для { $address } истёк

compose-rules-certificate-revoked = сертификат S/MIME для { $address } отозван

compose-rules-key-expires-before-sending = Срок действия ключа OpenPGP для { $address } истекает { $date }, до отправки этого сообщения: оно не уйдёт, если ключ не продлить заранее.

compose-rules-certificate-expires-before-sending = Срок действия сертификата S/MIME для { $address } истекает { $date }, до отправки этого сообщения: оно не уйдёт, если сертификат не обновить заранее.

compose-rules-blocked = Не отправлено: правило «{ $rule }» требует шифрования для { $who }, но { $reasons }. Ничего не было отправлено без шифрования.

compose-rules-blocked-conflict = Правило «{ $openpgp_rule }» требует OpenPGP для { $openpgp_address }, а правило «{ $smime_rule }» требует S/MIME для { $smime_address }: одно сообщение не может быть и тем, и другим. Отправьте им отдельные сообщения.

composer-rules-encryption-required = Шифрование остаётся включённым: правило «{ $rule }» требует его для { $who }.

composer-rules-kind-required = Правило «{ $rule }» требует шифрования { $kind }.

composer-rules-plain-doubt = Правило «{ $rule }» просит простой текст для этих получателей, но сообщение отформатировано.

composer-rules-looking-up-keys = Поиск ключей OpenPGP получателей…

composer-rules-cant-encrypt = Правило «{ $rule }» требует шифрования для { $who }, но { $reasons }. До тех пор его нельзя отправить.

composer-rules-encrypted = Зашифровано с помощью { $kind }, как требует правило «{ $rule }» для { $who }.

composer-rules-encrypted-preferred = Зашифровано, как предпочитает правило «{ $rule }».

composer-rules-prefers-encryption = Правило «{ $rule }» предпочитает шифрование, но здесь есть ключ или сертификат не для каждого получателя.

composer-rules-formatted = С форматированием (правило «{ $rule }»)

composer-rules-plain = Простой текст (правило «{ $rule }»)

composer-rules-signature = Подпись из правила «{ $rule }»

composer-rules-no-signature = Без подписи (правило «{ $rule }»)

recipient-rules-title = Правила для получателей

recipient-rules-explained = Выберите формат, подпись или шифрование для отдельных людей, доменов или отправителей. Для каждого получателя решает первое правило, которое что-то задаёт; сообщение нескольким получателям следует им всем: простой текст, если его просит любое правило, шифрование, если его требует любое.

recipient-rules-add = Добавить правило

recipient-rules-new-rule = Новое правило

recipient-rules-edit-rule = Изменить правило

recipient-rules-name-placeholder = Название (необязательно), например «Списки ядра»

recipient-rules-patterns-placeholder = Адреса и домены, например lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = Домен включает и свои поддомены. Разделяйте их запятыми или пробелами.

recipient-rules-organization-caption = «Внутри» означает в доменах организации (Отправка, выше) или в домене вашего адреса, если они не заданы.

recipient-rules-everyone-caption = Если ниже выбран один отправитель, это задаёт собственные значения по умолчанию для этого почтового ящика.

recipient-rules-applies-to = Применяется к

recipient-rules-applies-listed = Эти адреса и домены

recipient-rules-from = От

recipient-rules-every-sender = Все почтовые ящики

recipient-rules-removed-account = Удалённая учётная запись

recipient-rules-as-usual = Как обычно

recipient-rules-format-plain = Простой текст

recipient-rules-format-formatted = С форматированием

recipient-rules-signature-none = Без подписи

recipient-rules-signature-own = Эта подпись

recipient-rules-signature-placeholder = Подпись в Markdown или HTML

recipient-rules-encryption = Шифрование

recipient-rules-encryption-prefer = Когда возможно

recipient-rules-encryption-require = Всегда

recipient-rules-encryption-prefer-caption = Шифруется, когда здесь есть ключ или сертификат каждого получателя; иначе отправляется как обычно.

recipient-rules-encryption-require-caption = Никогда не отправляется без шифрования: пока ключа получателя нет, его срок истёк или он отозван, сообщение нельзя отправить.

recipient-rules-method = Тип

recipient-rules-cancel = Отмена

recipient-rules-save = Сохранить правило

recipient-rules-saved = Правило «{ $name }» сохранено

recipient-rules-edit = @Изменить правило

recipient-rules-remove = @Удалить правило

recipient-rules-move-up = @Переместить вверх

recipient-rules-move-down = @Переместить вниз

recipient-rules-turned-on = Правило включено

recipient-rules-too-many = Правил может быть не больше { $most }

recipient-rules-not-addresses = Это не адреса и не домены: { $words }

recipient-rules-needs-recipients = Добавьте хотя бы один адрес или домен

recipient-rules-needs-signature = Напишите подпись, которую задаёт это правило

recipient-rules-does-nothing = Выберите для этого правила формат, подпись или шифрование

recipient-rules-effect-prefers = Шифруется с помощью { $kind }, когда возможно

recipient-rules-effect-requires = Всегда шифруется с помощью { $kind }

recipient-rules-effect-from = От { $sender }

compose-rules-revocation-unchecked = не удалось проверить сертификат S/MIME для { $address } по списку отзыва его издателя ({ $why })

composer-rules-revocation-checked-when-sent = Сертификат S/MIME для { $address } проверяется по списку отзыва его издателя при отправке: если это невозможно, сообщение не уйдёт.

composer-rules-revocation-unknown = Здесь пока нет списка отзыва, охватывающего сертификат S/MIME для { $address } ({ $why }): список издателя загружается при отправке.

recipient-rules-check-revocation = Только если можно проверить отзыв

recipient-rules-check-revocation-caption = С S/MIME: отправляется, только когда действующий список отзыва издателя подтверждает, что сертификат каждого получателя не отозван.

recipient-rules-effect-revocation = Отзыв проверяется
