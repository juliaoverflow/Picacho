# Picacho по-русски (перевод locales/en; там же комментарии к каждому
# сообщению).

junk-section = Нежелательная почта

junk-filter-on-this-computer = Фильтровать спам на этом устройстве

junk-filter-on-this-computer-caption = Учится на почте, которую вы перемещаете в спам и из него, и перемещает в спам новую почту, в нежелательности которой уверен. Учится, даже когда выключен.

junk-sensitivity = Чувствительность

junk-sensitivity-caption = Насколько уверенным он должен быть, прежде чем сочтёт почту нежелательной.

junk-sensitivity-cautious = Осторожно

junk-sensitivity-balanced = Сбалансированно

junk-sensitivity-aggressive = Агрессивно

junk-spare-known = Никогда не считать спамом почту от знакомых

junk-spare-known-caption = Люди из вашей адресной книги и те, кому вы писали.

junk-mark-read = Помечать спам прочитанным

junk-reading-what-it-learned = Чтение того, чему он научился…

junk-taught = Пока обучен на нежелательных: { $spam }, и на хороших: { $ham }.

junk-needs-more = Он начнёт оценивать, когда у него будет ещё нежелательных: { $spam }, и хороших: { $ham }, чтобы учиться.

junk-learning = Обучение на почте здесь…

junk-checking = Поиск спама во входящих…

junk-forgetting = Забывание того, чему он научился…

junk-learn-from-mail-here = Учиться на почте здесь

junk-check-inboxes-now = Проверить входящие сейчас

junk-forget-what-it-learned = Забыть, чему он научился…

junk-forget-for-good = Забыть навсегда

junk-keep-it = Оставить

junk-learn-caption = «Учиться на почте здесь» берёт спам каждой учётной записи как нежелательную почту, а прочитанную почту её входящих — как хорошую. Выученное остаётся на этом устройстве в виде зашифрованных отпечатков, а не слов.

junk-trained = { $total ->
    [0] Нового для изучения нет: на почте здесь он уже учился.
   *[other] Изучено нежелательных сообщений: { $spam }, хороших: { $ham }.
}

junk-couldnt-learn = Фильтру спама не удалось обучиться: { $e }

junk-swept = { $count ->
    [0] Во входящих спама не найдено.
   *[other] Перемещено в спам сообщений: { $shown }.
}

junk-couldnt-check = Не удалось переместить спам везде: { $e }

junk-forgotten = Фильтр спама забыл всё, чему научился.

junk-couldnt-forget = Фильтру спама не удалось забыть: { $e }

junk-accounts = Учётные записи, которые оценивает фильтр спама

junk-server-headers = Заголовки спама от серверов

junk-server-headers-caption = Почтовые серверы со спам-фильтром (SpamAssassin, Rspamd, Microsoft 365) записывают свой вердикт в каждое сообщение. Верьте ему только для серверов, о которых знаете, что у них он есть: такие заголовки может написать кто угодно. Если сервер говорит, что почта не спам, это никогда не оставляет её вне спама.

junk-trust-server = Перемещать в спам почту, которую спам-фильтр сервера считает спамом

junk-score = Спам по баллам, начиная с

junk-score-caption = Ваш собственный порог для баллов SpamAssassin, Rspamd и других. Уровень уверенности в спаме у Microsoft следует собственному порогу.

junk-score-servers-own = Вердикт сервера

junk-score-at-least = { $score } и выше

junk-engine-spamassassin = SpamAssassin

junk-engine-rspamd = Rspamd

junk-engine-microsoft = Microsoft 365 и Exchange

junk-engine-other = Другие признаки спама

junk-server-says-spam = { $engine } на сервере пометил это сообщение как спам.

junk-server-says-spam-score = { $engine } на сервере пометил это сообщение как спам (баллы: { $score }).
