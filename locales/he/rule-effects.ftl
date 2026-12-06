# Picacho בעברית: תרגום של locales/en/rule-effects.ftl

rule-effects-too-much-sent = כללים שלחו { $count } הודעות מ-{ $email } בשעה האחרונה: השאר ימתינו עד השעה הבאה

rule-effects-template-gone = התבנית “{ $name }” שכלל משיב בה כבר אינה קיימת: בחרו אחרת בהגדרות ← כללים ופריסה

rule-effects-command-not-allowed = הפקודה “{ $command }” לא אושרה במחשב הזה: אשרו אותה בהגדרות ← כללים ופריסה

rule-effects-after-sending-failed = ההודעה נשלחה, אבל כלל לא הצליח לבצע הכול לאחר השליחה: { $error }
rule-effects-encrypted-not-forwarded = כללים אינם מעבירים הודעות מוצפנות
rule-effects-too-many-commands = יותר מדי פקודות ממתינות להרצה: הפקודה הזו הושמטה

rule-effects-command-didnt-start = לא ניתן להפעיל את { $program }
rule-effects-command-took-too-long = { $program } לקח זמן רב מדי ונעצר

## Extensions: programs handed a message as typed JSON

# $id: the extension's id (its folder's name)
rule-effects-extension-not-installed = ההרחבה “{ $id }” אינה מותקנת במחשב הזה

# $id: the extension's id; $why: what's wrong with its extension.json
rule-effects-extension-manifest = אי אפשר להשתמש בהרחבה “{ $id }”: ה-extension.json שלה אינו תקין ({ $why })

# $name: the extension's name
rule-effects-extension-not-allowed = ההרחבה “{ $name }” לא הותרה במחשב הזה, או שהשתנתה מאז: התירו אותה בהגדרות ← כללים ופריסה

rule-effects-extension-didnt-start = לא ניתן היה להפעיל את ההרחבה “{ $name }”

rule-effects-extension-took-too-long = ההרחבה “{ $name }” לקחה זמן רב מדי ונעצרה

rule-effects-extension-bad-answer = ההרחבה “{ $name }” השיבה בדבר ש-Picacho אינו מבין

# $detail: the first line of its error output, or its exit status
rule-effects-extension-failed = ההרחבה “{ $name }” נכשלה: { $detail }
