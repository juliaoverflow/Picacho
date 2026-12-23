# Picacho בעברית: תרגום של locales/en/compose-rules.ftl

compose-rules-method-any = OpenPGP או S/MIME

compose-rules-applies-internal = בתוך הארגון

compose-rules-applies-external = מחוץ לארגון

compose-rules-applies-everyone = כולם

compose-rules-and-more = { $names } ועוד { $more }

compose-rules-no-own-openpgp-key = אין לך מפתח OpenPGP משלך (הגדרות ← הצפנה)

compose-rules-key-missing = אין כאן מפתח OpenPGP עבור { $address }

compose-rules-key-expired-on = תוקף מפתח ה-OpenPGP של { $address } פג ב-{ $date }

compose-rules-key-expired = תוקף מפתח ה-OpenPGP של { $address } פג

compose-rules-key-revoked = מפתח ה-OpenPGP של { $address } בוטל

compose-rules-key-unsupported = מפתח ה-OpenPGP של { $address } משתמש בהצפנה ש-Picacho לא תומך בה

compose-rules-key-not-for-encryption = אי אפשר להצפין למפתח ה-OpenPGP של { $address }

compose-rules-certificate-missing = אין כאן תעודת S/MIME עבור { $address }

compose-rules-certificate-expired-on = תוקף תעודת ה-S/MIME של { $address } פג ב-{ $date }

compose-rules-certificate-expired = תוקף תעודת ה-S/MIME של { $address } פג

compose-rules-certificate-revoked = תעודת ה-S/MIME של { $address } בוטלה

compose-rules-key-expires-before-sending = תוקף מפתח ה-OpenPGP של { $address } פג ב-{ $date }, לפני שההודעה הזו נשלחת: היא לא תישלח אלא אם המפתח יחודש קודם.

compose-rules-certificate-expires-before-sending = תוקף תעודת ה-S/MIME של { $address } פג ב-{ $date }, לפני שההודעה הזו נשלחת: היא לא תישלח אלא אם התעודה תחודש קודם.

compose-rules-blocked = לא נשלח: הכלל „{ $rule }” מחייב הצפנה עבור { $who }, אבל { $reasons }. שום דבר לא נשלח ללא הצפנה.

compose-rules-blocked-conflict = הכלל „{ $openpgp_rule }” מחייב OpenPGP עבור { $openpgp_address } והכלל „{ $smime_rule }” מחייב S/MIME עבור { $smime_address }: הודעה אחת לא יכולה להיות שניהם. יש לשלוח להם הודעות נפרדות.

composer-rules-encryption-required = ההצפנה נשארת מופעלת: הכלל „{ $rule }” מחייב אותה עבור { $who }.

composer-rules-kind-required = הכלל „{ $rule }” מחייב הצפנת { $kind }.

composer-rules-plain-doubt = הכלל „{ $rule }” מבקש טקסט פשוט עבור הנמענים האלה, אבל ההודעה מעוצבת.

composer-rules-looking-up-keys = מחפש את מפתחות ה-OpenPGP של הנמענים…

composer-rules-cant-encrypt = הכלל „{ $rule }” מחייב הצפנה עבור { $who }, אבל { $reasons }. עד אז אי אפשר לשלוח אותה.

composer-rules-encrypted = מוצפן ב-{ $kind }, כפי שהכלל „{ $rule }” מחייב עבור { $who }.

composer-rules-encrypted-preferred = מוצפן, כפי שהכלל „{ $rule }” מעדיף.

composer-rules-prefers-encryption = הכלל „{ $rule }” מעדיף הצפנה, אבל לא לכל נמען יש כאן מפתח או תעודה.

composer-rules-formatted = מעוצב (הכלל „{ $rule }”)

composer-rules-plain = טקסט פשוט (הכלל „{ $rule }”)

composer-rules-signature = חתימה מהכלל „{ $rule }”

composer-rules-no-signature = ללא חתימה (הכלל „{ $rule }”)

recipient-rules-title = כללי נמענים

recipient-rules-explained = בחירת פורמט, חתימה או הצפנה לאנשים, דומיינים או שולחים מסוימים. לכל נמען מכריע הכלל הראשון שקובע משהו; הודעה לכמה נמענים פועלת לפי כולם: טקסט פשוט אם כלל כלשהו מבקש זאת, מוצפנת אם כלל כלשהו מחייב זאת.

recipient-rules-add = הוספת כלל

recipient-rules-new-rule = כלל חדש

recipient-rules-edit-rule = עריכת כלל

recipient-rules-name-placeholder = שם (לא חובה), כמו רשימות הליבה

recipient-rules-patterns-placeholder = כתובות ודומיינים, כמו lists.kernel.org, legal@example.com

recipient-rules-patterns-caption = דומיין כולל גם את תת-הדומיינים שלו. יש להפריד בפסיקים או ברווחים.

recipient-rules-organization-caption = „בתוך” פירושו בדומייני הארגון (שליחה, למעלה), או בדומיין של הכתובת שלך אם לא הוגדר אף אחד.

recipient-rules-everyone-caption = כשנבחר שולח אחד למטה, זה נותן לתיבת הדואר הזו ברירות מחדל משלה.

recipient-rules-applies-to = חל על

recipient-rules-applies-listed = הכתובות והדומיינים האלה

recipient-rules-from = מאת

recipient-rules-every-sender = כל תיבות הדואר

recipient-rules-removed-account = חשבון שהוסר

recipient-rules-as-usual = כרגיל

recipient-rules-format-plain = טקסט פשוט

recipient-rules-format-formatted = מעוצב

recipient-rules-signature-none = ללא חתימה

recipient-rules-signature-own = החתימה הזו

recipient-rules-signature-placeholder = החתימה, ב-Markdown או ב-HTML

recipient-rules-encryption = הצפנה

recipient-rules-encryption-prefer = כשאפשר

recipient-rules-encryption-require = תמיד

recipient-rules-encryption-prefer-caption = מוצפנת בכל פעם שהמפתח או התעודה של כל נמען נמצאים כאן; אחרת נשלחת כרגיל.

recipient-rules-encryption-require-caption = אף פעם לא נשלחת ללא הצפנה: כל עוד מפתח של נמען חסר, פג תוקף או בוטל, אי אפשר לשלוח את ההודעה.

recipient-rules-method = סוג

recipient-rules-cancel = ביטול

recipient-rules-save = שמירת הכלל

recipient-rules-saved = הכלל „{ $name }” נשמר

recipient-rules-edit = @עריכת הכלל

recipient-rules-remove = @הסרת הכלל

recipient-rules-move-up = @העברה למעלה

recipient-rules-move-down = @העברה למטה

recipient-rules-turned-on = הכלל מופעל

recipient-rules-too-many = יכולים להיות לכל היותר { $most } כללים

recipient-rules-not-addresses = אלה אינם כתובות או דומיינים: { $words }

recipient-rules-needs-recipients = יש להוסיף לפחות כתובת או דומיין אחד

recipient-rules-needs-signature = יש לכתוב את החתימה שהכלל הזה נותן

recipient-rules-does-nothing = יש לבחור פורמט, חתימה או הצפנה לכלל הזה

recipient-rules-effect-prefers = מוצפנת ב-{ $kind } כשאפשר

recipient-rules-effect-requires = תמיד מוצפנת ב-{ $kind }

recipient-rules-effect-from = מאת { $sender }

compose-rules-revocation-unchecked = לא ניתן היה לבדוק את תעודת ה-S/MIME של { $address } מול רשימת הביטולים של המנפיק שלה ({ $why })

composer-rules-revocation-checked-when-sent = תעודת ה-S/MIME של { $address } נבדקת מול רשימת הביטולים של המנפיק שלה בעת השליחה: ההודעה לא תישלח אם אי אפשר לבדוק.

composer-rules-revocation-unknown = עדיין אין כאן רשימת ביטולים שמכסה את תעודת ה-S/MIME של { $address } ({ $why }): הרשימה של המנפיק נטענת בעת השליחה.

recipient-rules-check-revocation = רק כשאפשר לבדוק ביטול

recipient-rules-check-revocation-caption = עם S/MIME: נשלחת רק אחרי שרשימת הביטולים העדכנית של המנפיק מאשרת שהתעודה של כל נמען לא בוטלה.

recipient-rules-effect-revocation = ביטול נבדק
